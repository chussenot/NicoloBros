//! Both characters through `Game` alone, with scripted input: the title
//! selection, Nico unchanged, and Lola's dash (docs/characters.md) seen from
//! the outside. The internals of the dash are in `dash.rs`.

use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::character::{DASH_COOLDOWN_TICKS, DASH_DISTANCE, DASH_TICKS};

const FLAT: &str = "\
..............................
..............................
P.............................
##############################";

const WALLED: &str = "\
..............
..............
P..B..........
##############";

/// A walker three tiles away, walking at the player.
const WALKER: &str = "\
..............
..............
P..w..........
##############";

const DASH_KEY: Input = Input {
    dash_pressed: true,
    ..NONE
};
const NONE: Input = Input {
    dash_pressed: false,
    slam_pressed: false,
    familiar_pressed: false,
    switch_pressed: false,
    wait_pressed: false,
    shake_pressed: false,
    up: false,
    down: false,
    back_pressed: false,
    second: Pad::NONE,
    left: false,
    right: false,
    jump: false,
    jump_pressed: false,
    run: false,
    start_pressed: false,
    pause_pressed: false,
};

/// A game on `map` with `who` chosen on the title, started, on the ground.
fn started(map: &str, who: Character) -> Game {
    let mut game = Game::with_level(Level::parse(map).unwrap());
    select(&mut game, who);
    game.step(&press_start());
    assert_eq!(game.screen(), Screen::Playing);
    assert_eq!(game.world().unwrap().player().character(), who);
    game
}

/// Chooses `who` with taps of the right arrow, one release step between.
fn select(game: &mut Game, who: Character) {
    for _ in 0..Character::ALL.len() {
        if game.character() == who {
            return;
        }
        game.step(&RIGHT);
        game.step(&NONE);
    }
    panic!("cannot select {who:?}");
}

fn x(game: &Game) -> f32 {
    game.world().unwrap().player().aabb().x
}

fn dashing(game: &Game) -> bool {
    game.world().unwrap().player().is_dashing()
}

/// Steps once and counts the dash events it emitted: (started, ended).
fn step_counting(game: &mut Game, input: Input) -> (usize, usize) {
    game.step(&input);
    let ev = game.drain_events();
    (
        ev.iter()
            .filter(|e| matches!(e, GameEvent::DashStarted { .. }))
            .count(),
        ev.iter()
            .filter(|e| matches!(e, GameEvent::DashEnded { .. }))
            .count(),
    )
}

fn idle(game: &mut Game, n: u32) {
    for _ in 0..n {
        game.step(&NONE);
    }
}

#[test]
fn title_selects_each_character_and_the_run_uses_it() {
    let mut game = Game::new();
    assert_eq!(game.character(), Character::Nico, "Nico is the default");
    game.step(&RIGHT);
    assert_eq!(game.character(), Character::Lola);
    game.step(&RIGHT);
    assert_eq!(game.character(), Character::Lola, "held is not a new tap");
    game.step(&NONE);
    game.step(&RIGHT);
    assert_eq!(game.character(), Character::Nico, "wraps");
    game.step(&NONE);
    game.step(&Input { left: true, ..NONE });
    assert_eq!(game.character(), Character::Lola, "left wraps back");
    game.step(&press_start());
    assert_eq!(game.world().unwrap().player().character(), Character::Lola);

    // The choice is made on the title: the arrows in play do not change it.
    game.step(&NONE);
    game.step(&RIGHT);
    assert_eq!(game.world().unwrap().player().character(), Character::Lola);
}

/// Nico's run: walk, run, jump, with the dash key hammered or not.
fn nico_trace(hammer_dash: bool) -> Vec<(f32, f32)> {
    let mut game = started(FLAT, Character::Nico);
    let script = |t: u32| -> Input {
        Input {
            right: !(240..=330).contains(&t),
            run: (120..240).contains(&t),
            jump: (300..330).contains(&t),
            jump_pressed: t == 300,
            dash_pressed: hammer_dash && t.is_multiple_of(7),
            ..NONE
        }
    };
    (0..420)
        .map(|t| {
            game.step(&script(t));
            let p = game.world().unwrap().player().aabb();
            (p.x, p.y)
        })
        .collect()
}

#[test]
fn nico_ignores_the_dash_key_and_keeps_his_movement() {
    let plain = nico_trace(false);
    assert_eq!(plain, nico_trace(true), "dash key changes nothing for Nico");

    let mut game = started(FLAT, Character::Nico);
    for _ in 0..30 {
        let (s, e) = step_counting(&mut game, DASH_KEY);
        assert_eq!((s, e), (0, 0));
        assert!(!dashing(&game));
    }
    // Walk, run and jump apex of the scripted trace above.
    let ground_y = plain[0].1;
    let apex = plain[300..330]
        .iter()
        .map(|p| ground_y - p.1)
        .fold(f32::MIN, f32::max);
    assert_eq!(
        (plain[119].0, plain[239].0, apex),
        GOLDEN_NICO,
        "walk x@120, run x@240, jump apex"
    );
}

#[test]
fn lola_walks_runs_and_jumps_like_nico_and_steers_better_in_the_air() {
    let trace = |who| {
        let mut game = started(FLAT, who);
        (0..420)
            .map(|t| {
                game.step(&Input {
                    right: !(240..=330).contains(&t),
                    run: (120..240).contains(&t),
                    jump: (300..330).contains(&t),
                    jump_pressed: t == 300,
                    ..NONE
                });
                let body = game.world().unwrap().player().aabb();
                (body.x, body.y)
            })
            .collect::<Vec<_>>()
    };
    let (lola, nico) = (trace(Character::Lola), trace(Character::Nico));
    // On the ground, and straight up, to the tick she steers in the air.
    assert_eq!(lola[..331], nico[..331]);
    let heights = |run: &[(f32, f32)]| run.iter().map(|p| p.1).collect::<Vec<_>>();
    assert_eq!(heights(&lola), heights(&nico), "jumps are as high");
    assert!(
        lola[419].0 > nico[419].0,
        "and she gets going sooner up there"
    );
}

#[test]
fn dash_runs_its_duration_and_distance_then_stops_producing_events() {
    let mut game = started(FLAT, Character::Lola);
    let x0 = x(&game);
    assert_eq!(step_counting(&mut game, DASH_KEY), (1, 0));
    for _ in 1..DASH_TICKS - 1 {
        assert_eq!(step_counting(&mut game, NONE), (0, 0));
        assert!(dashing(&game));
    }
    assert_eq!(step_counting(&mut game, NONE), (0, 1), "ends on tick 24");
    assert!(!dashing(&game));
    assert!((x(&game) - x0 - DASH_DISTANCE).abs() < 0.01);
    idle(&mut game, 200);
    assert_eq!(game.drain_events().len(), 0, "no stray dash events");
}

#[test]
fn dash_into_a_wall_stops_at_it_and_never_passes() {
    let mut game = started(WALLED, Character::Lola);
    let wall_x = 3.0 * 32.0;
    let right_edge = |g: &Game| x(g) + g.world().unwrap().player().aabb().w;
    // Walk close, then dash from two tiles short of the wall.
    while right_edge(&game) < wall_x - 40.0 {
        game.step(&RIGHT);
    }
    game.step(&NONE);
    let mut ends = 0;
    let mut starts = 0;
    for t in 0..DASH_TICKS * 2 {
        let (s, e) = step_counting(&mut game, if t == 0 { DASH_KEY } else { NONE });
        starts += s;
        ends += e;
        assert!(right_edge(&game) <= wall_x + 0.001, "tunnelled at tick {t}");
    }
    assert_eq!((starts, ends), (1, 1), "one start, one end");
    assert!(!dashing(&game));
    assert!(
        wall_x - right_edge(&game) < 1.0,
        "stopped flush against the wall"
    );
    assert!(game.world().unwrap().player().on_ground());
}

#[test]
fn cooldown_blocks_for_exactly_its_length_then_allows_another() {
    let mut game = started(FLAT, Character::Lola);
    step_counting(&mut game, DASH_KEY);
    for _ in 1..DASH_TICKS {
        step_counting(&mut game, NONE);
    }
    assert!(!dashing(&game));
    // Presses on cooldown ticks 1..=59 do nothing (and are not remembered).
    for i in 1..DASH_COOLDOWN_TICKS {
        assert_eq!(step_counting(&mut game, DASH_KEY), (0, 0), "cooldown {i}");
        assert!(!dashing(&game));
    }
    // Nothing pressed on tick 60; the press on 61 is the first to work.
    assert_eq!(step_counting(&mut game, NONE), (0, 0));
    assert_eq!(step_counting(&mut game, DASH_KEY), (1, 0));
}

#[test]
fn presses_during_a_dash_neither_extend_nor_queue_one() {
    let mut game = started(FLAT, Character::Lola);
    let x0 = x(&game);
    let (mut started_n, mut ended_n, mut x_end) = (0, 0, 0.0);
    for _ in 0..DASH_TICKS + DASH_COOLDOWN_TICKS - 1 {
        let (s, e) = step_counting(&mut game, DASH_KEY);
        started_n += s;
        ended_n += e;
        if e > 0 {
            x_end = x(&game);
        }
    }
    assert_eq!((started_n, ended_n), (1, 1));
    assert!((x_end - x0 - DASH_DISTANCE).abs() < 0.01, "one dash only");
}

#[test]
fn a_stunned_lola_cannot_dash() {
    let mut game = started(WALKER, Character::Lola);
    let mut hurt = false;
    for _ in 0..600 {
        game.step(&NONE);
        if game.drain_events().contains(&GameEvent::PlayerHurt) {
            hurt = true;
            break;
        }
    }
    assert!(hurt, "the walker reaches Lola");
    assert_eq!(step_counting(&mut game, DASH_KEY), (0, 0));
    assert!(!dashing(&game));
}

#[test]
fn autopilot_finishes_level_1_with_both_characters() {
    let mut dashes = [0, 0];
    for (i, who) in Character::ALL.into_iter().enumerate() {
        let mut game = Game::new();
        select(&mut game, who);
        game.step(&press_start());
        let mut bot = Autopilot::default();
        for _ in 0..(300.0 / TICK) as usize {
            let input = bot.input(game.world().unwrap());
            game.step(&input);
            dashes[i] += game
                .drain_events()
                .iter()
                .filter(|e| matches!(e, GameEvent::DashStarted { .. }))
                .count();
            if game.screen() != Screen::Playing {
                break;
            }
        }
        assert_eq!(game.screen(), Screen::LevelComplete, "{who:?}");
    }
    assert_eq!(dashes[0], 0, "Nico never dashes");
    assert!(dashes[1] > 0, "the bot makes Lola dash");
}

#[test]
fn two_lola_runs_are_identical() {
    let run = || {
        let mut game = Game::new();
        select(&mut game, Character::Lola);
        game.step(&press_start());
        let mut bot = Autopilot::default();
        let mut log = Vec::new();
        for _ in 0..3000 {
            let input = bot.input(game.world().unwrap());
            game.step(&input);
            let p = game.world().unwrap().player().aabb();
            log.push((p.x, p.y, game.drain_events()));
        }
        log
    };
    assert_eq!(run(), run());
}
/// Measured on the commit before the dash (89218f2) with the same script.
const GOLDEN_NICO: (f32, f32, f32) = (201.16667, 526.8542, 115.9375);
