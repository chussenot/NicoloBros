//! Lola's cat, seen from outside through [`Game`] with scripted input. The
//! rules are in docs/characters.md.

use super::*;
use crate::game::familiar::{CAT_COOLDOWN_TICKS, CAT_MAX_COINS, CAT_REACH, FOLLOW_STEPS, REST_GAP};
use crate::game::world::{CAT_SCORE, COIN_SCORE};

const NONE: Input = Input {
    right: false,
    ..RIGHT
};
const CALL: Input = Input {
    familiar_pressed: true,
    ..NONE
};
const LEFT: Input = Input { left: true, ..NONE };

const FLAT: &str = "\
..............................
..............................
..............................
..............................
....P.........................
##############################";

/// A coin far off keeps the level parseable; the walker starts 6 tiles ahead.
const WALKER: &str = "\
..............................
..............................
....P.....w...................
##############################";

/// Lola as the player on `map`.
fn lola(map: &str) -> Game {
    play(map, Character::Lola)
}

fn play(map: &str, who: Character) -> Game {
    let mut game = Game::with_level(Level::parse(map).unwrap());
    game.set_character(who);
    game.step(&press_start());
    game
}

fn cat(game: &Game) -> &Familiar {
    game.world().unwrap().familiar().expect("Lola has a cat")
}

fn player(game: &Game) -> &Player {
    game.world().unwrap().player()
}

fn steps(game: &mut Game, input: Input, n: usize) {
    for _ in 0..n {
        game.step(&input);
    }
}

fn count(events: &[GameEvent], want: impl Fn(&GameEvent) -> bool) -> usize {
    events.iter().filter(|e| want(e)).count()
}

/// Calls the cat and steps until it is home again. Returns the events.
fn errand(game: &mut Game) -> Vec<GameEvent> {
    game.drain_events();
    game.step(&CALL);
    for _ in 0..1200 {
        game.step(&NONE);
        if cat(game).is_ready() {
            return game.drain_events();
        }
    }
    panic!("the cat never came back");
}

fn jump_right() -> Input {
    Input {
        jump: true,
        jump_pressed: true,
        ..RIGHT
    }
}

#[test]
fn only_lola_has_a_cat_and_nico_cannot_call_one() {
    let mut nico = play(WALKER, Character::Nico);
    let mut same = play(WALKER, Character::Nico);
    assert!(nico.world().unwrap().familiar().is_none());
    for _ in 0..300 {
        nico.step(&CALL);
        same.step(&NONE);
        assert_eq!(nico.drain_events(), same.drain_events());
        assert_eq!(nico.world(), same.world());
    }
    let lola = lola(WALKER);
    assert!(cat(&lola).is_ready());
    assert_eq!(cat(&lola).anim(), FamiliarAnim::Sit);
}

#[test]
fn it_trots_behind_and_sits_beside_her_when_she_stops() {
    let mut game = lola(FLAT);
    steps(&mut game, RIGHT, 120);
    assert_eq!(cat(&game).anim(), FamiliarAnim::Run);
    assert_eq!(cat(&game).facing(), Facing::Right);
    let gap = player(&game).feet().x - cat(&game).feet().x;
    assert!((25.0..60.0).contains(&gap), "behind by {gap}");
    steps(&mut game, NONE, 120);
    assert_eq!(cat(&game).anim(), FamiliarAnim::Sit);
    let gap = (player(&game).feet().x - cat(&game).feet().x).abs();
    assert!((REST_GAP..60.0).contains(&gap), "rests at {gap}");
    steps(&mut game, LEFT, 200);
    assert_eq!(cat(&game).facing(), Facing::Left);
}

#[test]
fn it_follows_her_jump_along_the_same_arc() {
    let mut game = lola(FLAT);
    steps(&mut game, RIGHT, 60);
    let floor = player(&game).feet().y;
    game.step(&jump_right());
    let (mut hers, mut its) = (floor, floor);
    for _ in 0..150 {
        game.step(&Input {
            jump: true,
            ..RIGHT
        });
        hers = hers.min(player(&game).feet().y);
        its = its.min(cat(&game).feet().y);
    }
    assert!(hers < floor - 60.0, "she jumped");
    assert_eq!(hers, its, "the same height");
    assert_eq!(cat(&game).feet().y, floor, "and landed");
}

#[test]
fn it_never_rests_in_mid_air() {
    // Lola jumps and stops dead on landing: the cat was still in the air.
    let mut game = lola(FLAT);
    steps(&mut game, RIGHT, 60);
    game.step(&jump_right());
    while !player(&game).on_ground() {
        game.step(&RIGHT);
    }
    let floor = player(&game).feet().y;
    steps(&mut game, NONE, 2 * FOLLOW_STEPS + 120);
    assert_eq!(cat(&game).feet().y, floor);
    assert_eq!(cat(&game).anim(), FamiliarAnim::Sit);
}

#[test]
fn called_it_pounces_on_the_enemy_ahead_for_a_flat_score() {
    let mut game = lola(WALKER);
    let events = errand(&mut game);
    assert_eq!(
        count(&events, |e| matches!(e, GameEvent::CatSent { .. })),
        1
    );
    assert_eq!(
        count(&events, |e| matches!(e, GameEvent::CatStruck { .. })),
        1
    );
    assert_eq!(
        count(&events, |e| matches!(e, GameEvent::EnemyStomped { .. })),
        0
    );
    let world = game.world().unwrap();
    assert_eq!(world.score(), CAT_SCORE);
    assert!(world.enemies().is_empty());
    assert_eq!(world.hearts(), world.max_hearts());
}

#[test]
fn an_enemy_behind_or_out_of_reach_is_left_alone() {
    for map in [
        "\
..............................
..............................
.w......P.....................
##############################",
        "\
..............................
..............................
....P...........w.............
##############################",
    ] {
        let mut game = lola(map);
        game.step(&CALL);
        let events = game.drain_events();
        assert_eq!(
            count(&events, |e| matches!(e, GameEvent::CatIdle { .. })),
            1
        );
        assert!(cat(&game).is_ready(), "a call for nothing costs nothing");
    }
}

#[test]
fn enemies_come_before_coins_and_coins_before_nothing() {
    let mut game = lola(
        "\
..............................
..............................
....Po...w....................
##############################",
    );
    let events = errand(&mut game);
    assert_eq!(
        count(&events, |e| matches!(e, GameEvent::CatStruck { .. })),
        1
    );
    assert_eq!(game.world().unwrap().coin_count(), 0);
    let events = errand(&mut game);
    assert_eq!(
        count(&events, |e| matches!(e, GameEvent::CoinCollected { .. })),
        1
    );
    assert_eq!(game.world().unwrap().score(), CAT_SCORE + COIN_SCORE);
}

#[test]
fn it_brings_back_at_most_five_coins_from_within_reach() {
    let mut game = lola(
        "\
..............................
......ooo.....................
..P...ooooooooo...............
##############################",
    );
    let start = player(&game).center();
    let events = errand(&mut game);
    let mut taken = 0;
    for e in &events {
        if let GameEvent::CoinCollected { x, y } = *e {
            taken += 1;
            let (dx, dy) = (x - start.x, y - start.y);
            let d = (dx * dx + dy * dy).sqrt();
            assert!(d <= CAT_REACH, "{d} px away");
        }
    }
    assert_eq!(taken, CAT_MAX_COINS);
    assert_eq!(game.world().unwrap().coin_count(), CAT_MAX_COINS);
}

#[test]
fn it_never_goes_through_walls() {
    let mut game = lola(
        "\
#######.......................
#.....#.......................
#.....#.......................
#..P..#o.w....................
##############################",
    );
    game.step(&CALL);
    let events = game.drain_events();
    assert_eq!(
        count(&events, |e| matches!(e, GameEvent::CatIdle { .. })),
        1
    );
    assert_eq!(
        count(&events, |e| matches!(e, GameEvent::CatSent { .. })),
        0
    );
}

#[test]
fn it_waits_out_the_cooldown_between_errands() {
    let mut game = lola(
        "\
..............................
..............................
....P.o......................o
##############################",
    );
    game.step(&CALL);
    let mut home_at = None;
    for t in 0..1000u32 {
        // Called on every step: nothing may queue or shorten the wait.
        game.step(&CALL);
        let sitting = !matches!(cat(&game).anim(), FamiliarAnim::Leap);
        let done = game.world().unwrap().coin_count() == 1;
        if done && sitting && home_at.is_none() {
            home_at = Some(t);
        }
        if cat(&game).is_ready() {
            let waited = t - home_at.expect("came home first");
            assert!(
                waited <= CAT_COOLDOWN_TICKS + 60 && waited + 60 >= CAT_COOLDOWN_TICKS,
                "{waited}"
            );
            return;
        }
    }
    panic!("never ready again");
}

#[test]
fn a_target_that_is_gone_sends_it_home() {
    // Lola runs onto the coin herself while the cat is on its way.
    let mut game = lola(
        "\
..............................
..............................
....Po........................
##############################",
    );
    steps(&mut game, RIGHT, 10);
    game.step(&Input {
        familiar_pressed: true,
        ..RIGHT
    });
    let mut events = game.drain_events();
    for _ in 0..600 {
        game.step(&RIGHT);
        events.extend(game.drain_events());
    }
    assert_eq!(
        count(&events, |e| matches!(e, GameEvent::CoinCollected { .. })),
        1,
        "one coin, collected once"
    );
    assert_eq!(game.world().unwrap().coin_count(), 1);
    assert!(cat(&game).is_ready());
}

#[test]
fn it_comes_back_in_a_puff_when_the_way_is_blocked() {
    // The cat goes left for the coin while Lola drops into the shaft.
    let mut game = lola(
        "\
..............................
o.....P.......................
#######.######################
#######.######################
#######.######################
#######.######################
##############################",
    );
    steps(&mut game, RIGHT, 1);
    game.step(&CALL);
    let mut events = game.drain_events();
    for t in 0..600 {
        game.step(if t < 20 { &RIGHT } else { &NONE });
        events.extend(game.drain_events());
    }
    assert_eq!(
        count(&events, |e| matches!(e, GameEvent::CoinCollected { .. })),
        1
    );
    assert_eq!(
        count(&events, |e| matches!(e, GameEvent::CatPuffed { .. })),
        2,
        "vanishes there, appears here"
    );
    assert!(cat(&game).is_ready());
    let d = player(&game).feet().x - cat(&game).feet().x;
    assert!(d.abs() < 40.0 && player(&game).feet().y == cat(&game).feet().y);
}

#[test]
fn a_lost_life_brings_it_back_to_her_side() {
    let mut game = lola(
        "\
..............................
..............................
....P..o......................
######...#####################",
    );
    steps(&mut game, RIGHT, 20);
    game.step(&Input {
        familiar_pressed: true,
        ..RIGHT
    });
    while !player(&game).is_dead() {
        game.step(&RIGHT);
    }
    let frozen = cat(&game).clone();
    steps(&mut game, CALL, 50);
    assert_eq!(*cat(&game), frozen, "no calls while she is dead");
    while player(&game).is_dead() {
        game.step(&NONE);
    }
    assert!(cat(&game).is_ready() && !cat(&game).is_gone());
    assert!((player(&game).feet().x - cat(&game).feet().x).abs() < 40.0);
}

#[test]
fn it_never_hangs_in_the_air_while_she_is_dead() {
    // Into the pit at a run, with the cat right behind.
    let mut game = lola(
        "\
..............................
..............................
....P.........................
##########...#################",
    );
    let mut events = Vec::new();
    while !player(&game).is_dead() {
        game.step(&RIGHT);
        events = game.drain_events();
    }
    assert!(cat(&game).is_gone());
    assert_eq!(
        count(&events, |e| matches!(e, GameEvent::CatPuffed { .. })),
        1
    );
}

#[test]
fn it_does_not_touch_checkpoints_or_the_goal() {
    let mut game = lola(
        "\
..............................
..............................
....P..C.oG...................
##############################",
    );
    let events = errand(&mut game);
    assert_eq!(game.screen(), Screen::Playing);
    assert_eq!(game.world().unwrap().coin_count(), 1);
    assert_eq!(
        count(&events, |e| matches!(
            e,
            GameEvent::CheckpointReached { .. } | GameEvent::LevelComplete
        )),
        0
    );
}

#[test]
fn nothing_happens_while_paused() {
    let mut game = lola(WALKER);
    game.step(&press_pause());
    game.drain_events();
    let frozen = game.world().unwrap().clone();
    steps(&mut game, CALL, 60);
    assert_eq!(*game.world().unwrap(), frozen);
    assert!(game.drain_events().is_empty());
}

#[test]
fn it_stays_out_of_solid_tiles_for_a_whole_run() {
    let mut game = Game::new();
    game.set_character(Character::Lola);
    game.step(&press_start());
    let mut bot = crate::game::autopilot::Autopilot::default();
    let (mut struck, mut t) = (0, 0);
    while game.screen() == Screen::Playing {
        let input = bot.input(game.world().unwrap());
        game.step(&input);
        struck += count(&game.drain_events(), |e| {
            matches!(e, GameEvent::CatStruck { .. })
        });
        let world = game.world().unwrap();
        let c = world.familiar().unwrap().center();
        let (tx, ty) = (physics::tile_coord(c.x), physics::tile_coord(c.y));
        assert!(!world.level().is_solid(tx, ty), "in a tile at tick {t}");
        t += 1;
    }
    assert_eq!(game.screen(), Screen::LevelComplete);
    assert!(struck >= 3, "the bot used the cat: {struck}");
}

fn jump_up() -> Input {
    Input {
        jump: true,
        jump_pressed: true,
        ..NONE
    }
}

const HOLD_JUMP: Input = Input { jump: true, ..NONE };

/// The cat's box overlaps a solid tile.
fn in_a_wall(game: &Game) -> bool {
    let body = cat(game).aabb();
    let (c0, c1) = body.tile_cols();
    let (r0, r1) = body.tile_rows();
    let level = game.world().unwrap().level();
    (r0..=r1).any(|ty| (c0..=c1).any(|tx| level.is_solid(tx, ty)))
}

/// Some floor right under the cat's box.
fn has_floor(game: &Game) -> bool {
    let body = cat(game).aabb();
    let (c0, c1) = body.tile_cols();
    let below = physics::tile_coord(body.bottom() + 1.0);
    (c0..=c1).any(|tx| game.world().unwrap().level().supports(tx, below))
}

#[test]
fn an_enemy_only_lola_can_reach_still_comes_before_a_coin() {
    // She jumps and sees over the wall; the cat, below, sees only the coin.
    let mut game = lola(
        "\
..............................
..............................
..............................
..............................
.oP.#....w....................
##############################",
    );
    steps(&mut game, RIGHT, 5);
    game.step(&jump_up());
    while !cat(&game).sees_enemy(
        game.world().unwrap().level(),
        player(&game),
        game.world().unwrap().enemies(),
    ) {
        game.step(&HOLD_JUMP);
        assert!(!player(&game).on_ground(), "she sees over the wall");
    }
    game.drain_events();
    game.step(&Input { jump: true, ..CALL });
    assert!(cat(&game).is_pouncing());
    steps(&mut game, NONE, 600);
    let events = game.drain_events();
    assert_eq!(
        count(&events, |e| matches!(e, GameEvent::CatStruck { .. })),
        1
    );
    assert_eq!(game.world().unwrap().coin_count(), 0);
}

#[test]
fn it_does_not_rest_in_the_air_beside_a_plank() {
    for tap in 0..30 {
        let mut game = lola(
            "\
..............................
..............................
..............................
.....===......................
..............................
....P.........................
##############################",
        );
        steps(&mut game, RIGHT, tap);
        steps(&mut game, NONE, 100);
        game.step(&jump_up());
        steps(&mut game, HOLD_JUMP, 60);
        steps(&mut game, NONE, 300);
        assert_eq!(cat(&game).anim(), FamiliarAnim::Sit);
        assert!(has_floor(&game), "tap {tap}: {:?}", cat(&game).feet());
    }
}

#[test]
fn a_hop_under_a_low_ceiling_keeps_it_out_of_the_bricks() {
    let mut game = lola(
        "\
..............................
..............................
BBB...........................
..............................
...P..........................
##############################",
    );
    game.step(&jump_up());
    for t in 0..200 {
        assert!(!in_a_wall(&game), "step {t}: {:?}", cat(&game).feet());
        game.step(&HOLD_JUMP);
    }
}

#[test]
fn it_follows_her_down_a_small_step() {
    for run in 0..60 {
        let mut game = lola(
            "\
..............................
..............................
...P..........................
######........................
##############################",
        );
        steps(&mut game, RIGHT, run);
        steps(&mut game, NONE, 300);
        assert!(has_floor(&game), "run {run}: {:?}", cat(&game).feet());
        let centre = cat(&game).feet();
        let below = physics::tile_coord(centre.y + 1.0);
        let over = game
            .world()
            .unwrap()
            .level()
            .supports(physics::tile_coord(centre.x), below);
        let on_the_lip_with_her = player(&game).feet().y == centre.y;
        assert!(over || on_the_lip_with_her, "run {run}: {centre:?}");
    }
}

#[test]
fn it_is_not_frozen_in_the_air_when_the_goal_is_reached() {
    // Mid-pounce as Lola walks into the goal.
    let mut game = lola(
        "\
..............................
..............................
....P.G....w..................
##############################",
    );
    let mut called = false;
    while game.screen() == Screen::Playing {
        let near = player(&game).feet().x > 5.0 * TILE + 10.0;
        game.step(&Input {
            familiar_pressed: near && !called,
            ..RIGHT
        });
        called |= near;
    }
    assert_eq!(game.screen(), Screen::LevelComplete);
    assert!(!cat(&game).is_gone());
    assert!(!cat(&game).is_pouncing());
    assert_eq!(cat(&game).anim(), FamiliarAnim::Sit);
    assert!(has_floor(&game));
}

#[test]
fn whatever_lola_does_in_level_1_it_rests_on_floor_and_outside_walls() {
    // The bot's moves, interrupted by a fixed scramble of stops, hops and calls.
    let mut game = Game::new();
    game.set_character(Character::Lola);
    game.step(&press_start());
    let mut bot = crate::game::autopilot::Autopilot::default();
    let mut seed = 0x9E37_79B9u32;
    let mut scramble = NONE;
    let mut runs = 0;
    for t in 0..60_000u32 {
        if t % 24 == 0 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            scramble = Input {
                left: seed & 7 == 0,
                right: seed & 3 == 1,
                jump: seed & 16 != 0,
                run: seed & 32 != 0,
                ..NONE
            };
        }
        let input = if (t / 240) % 2 == 0 {
            bot.input(game.world().unwrap())
        } else {
            Input {
                jump_pressed: t % 24 == 0 && scramble.jump,
                familiar_pressed: t % 97 == 0,
                ..scramble
            }
        };
        game.step(&input);
        if game.screen() != Screen::Playing {
            // Over or won: back to the title and into another run.
            runs += 1;
            game.step(&press_start());
            game.step(&press_start());
            bot = crate::game::autopilot::Autopilot::default();
            continue;
        }
        let cat = cat(&game);
        if cat.anim() == FamiliarAnim::Sit && !cat.is_gone() {
            assert!(has_floor(&game), "tick {t}: no floor at {:?}", cat.feet());
            assert!(!in_a_wall(&game), "tick {t}: in a wall at {:?}", cat.feet());
        }
    }
    assert!(runs > 0, "some runs end and start over");
}
