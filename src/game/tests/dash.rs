//! Lola's dash (docs/characters.md): activation, length, cooldown, ignored
//! presses, the wall, and Nico unaffected.

use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::character::{DASH_COOLDOWN_TICKS, DASH_DISTANCE, DASH_SPEED, DASH_TICKS};
use crate::game::player::PlayerAnim;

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

struct Run {
    world: World,
    events: Vec<GameEvent>,
}

impl Run {
    fn new(map: &str, who: Character) -> Run {
        Run {
            world: World::with_character(Level::parse(map).unwrap(), who),
            events: Vec::new(),
        }
    }

    fn step(&mut self, input: Input) {
        self.world.step(&input, &mut self.events);
    }

    fn idle(&mut self, n: usize) {
        for _ in 0..n {
            self.step(Input::default());
        }
    }

    fn x(&self) -> f32 {
        self.world.player().aabb().x
    }

    fn count(&self, want: fn(&GameEvent) -> bool) -> usize {
        self.events.iter().filter(|e| want(e)).count()
    }

    fn starts(&self) -> usize {
        self.count(|e| matches!(e, GameEvent::DashStarted { .. }))
    }

    fn ends(&self) -> usize {
        self.count(|e| matches!(e, GameEvent::DashEnded { .. }))
    }
}

const DASH: Input = Input {
    dash_pressed: true,
    ..NO_INPUT
};
const NO_INPUT: Input = Input {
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

#[test]
fn press_starts_a_dash_that_lasts_exactly_its_ticks() {
    let mut run = Run::new(FLAT, Character::Lola);
    let x0 = run.x();
    run.step(DASH);
    assert!(run.world.player().is_dashing());
    assert_eq!(run.world.player().anim(), PlayerAnim::Dash);
    assert_eq!(run.starts(), 1, "DashStarted on the first tick");
    assert_eq!(run.ends(), 0);
    for _ in 1..DASH_TICKS - 1 {
        run.step(NO_INPUT);
        assert!(run.world.player().is_dashing());
    }
    assert_eq!(run.ends(), 0, "not before the last tick");
    run.step(NO_INPUT);
    assert!(!run.world.player().is_dashing());
    assert_eq!(run.ends(), 1, "DashEnded on the 24th tick");
    assert!(
        (run.x() - x0 - DASH_DISTANCE).abs() < 0.01,
        "{}",
        run.x() - x0
    );
    assert_eq!(run.world.player().velocity().x, DASH_SPEED, "all of it");
    assert_eq!(run.world.player().velocity().y, 0.0);
    assert!(run.world.player().on_ground(), "still standing after");
}

#[test]
fn dash_goes_the_facing_way_whatever_is_held() {
    let mut run = Run::new(FLAT, Character::Lola);
    run.step(Input {
        left: true,
        ..NO_INPUT
    });
    let x = run.x();
    run.step(Input {
        dash_pressed: true,
        right: true,
        ..NO_INPUT
    });
    assert!(run.x() < x, "facing left: the dash does not go right");
}

#[test]
fn air_dash_is_flat() {
    let mut run = Run::new(FLAT, Character::Lola);
    run.step(Input {
        jump: true,
        jump_pressed: true,
        ..NO_INPUT
    });
    run.idle(10);
    let y = run.world.player().aabb().y;
    run.step(DASH);
    run.idle(DASH_TICKS as usize - 2);
    assert!(run.world.player().is_dashing());
    assert_eq!(run.world.player().aabb().y, y, "no gravity, no rise");
}

#[test]
fn presses_during_dash_and_cooldown_are_ignored_not_buffered() {
    let mut run = Run::new(FLAT, Character::Lola);
    run.step(DASH);
    run.step(DASH);
    run.step(DASH);
    assert_eq!(run.starts(), 1, "press during the dash");
    run.idle(DASH_TICKS as usize - 3);
    assert_eq!(run.ends(), 1);
    // The dash just ended: cooldown runs for DASH_COOLDOWN_TICKS ticks.
    run.step(DASH);
    assert!(!run.world.player().is_dashing());
    run.idle(DASH_COOLDOWN_TICKS as usize - 3);
    run.step(DASH);
    assert_eq!(run.starts(), 1, "still cooling down, nothing buffered");
    run.step(NO_INPUT);
    assert!(
        !run.world.player().is_dashing(),
        "no dash from a buffered press"
    );
    run.step(DASH);
    assert_eq!(run.starts(), 2, "after the cooldown a press works");
    assert!(run.world.player().is_dashing());
}

#[test]
fn a_wall_ends_the_dash_and_starts_the_cooldown() {
    let mut run = Run::new(WALLED, Character::Lola);
    run.step(DASH);
    run.idle(DASH_TICKS as usize);
    assert!(!run.world.player().is_dashing());
    assert_eq!(run.x() + 22.0, 3.0 * TILE, "stopped at the wall");
    assert_eq!(run.starts(), 1);
    assert_eq!(run.ends(), 1);
    assert_eq!(run.world.player().velocity().x, 0.0);
    run.step(DASH);
    assert_eq!(run.starts(), 1, "cooldown is running after a wall stop");
}

#[test]
fn nico_never_dashes() {
    let mut nico = Run::new(FLAT, Character::Nico);
    let mut plain = Run::new(FLAT, Character::Nico);
    for t in 0..200 {
        let walk = Input {
            right: t < 150,
            ..NO_INPUT
        };
        nico.step(Input {
            dash_pressed: true,
            ..walk
        });
        plain.step(walk);
        assert_eq!(nico.world.player(), plain.world.player(), "tick {t}");
        assert!(!nico.world.player().is_dashing());
    }
    assert_eq!(nico.starts() + nico.ends(), 0);
}

#[test]
fn being_hurt_ends_the_dash_and_respawn_clears_the_cooldown() {
    let mut run = Run::new(
        "\
..............
..............
P..w..........
##############",
        Character::Lola,
    );
    run.step(DASH);
    run.idle(40);
    assert_eq!(run.count(|e| *e == GameEvent::PlayerHurt), 1);
    assert_eq!(run.ends(), 1, "the hit ended the dash, once");
    assert!(run.world.player().dash_cooldown > 0);
    // A new life: same character, cooldown gone.
    run.world.player.die(crate::game::DeathCause::Hit);
    run.idle(crate::game::player::DEATH_TICKS as usize + 2);
    assert!(!run.world.player().is_dead());
    assert_eq!(run.world.player().character(), Character::Lola);
    run.step(DASH);
    assert!(run.world.player().is_dashing());
}

#[test]
fn title_arrows_pick_the_character_and_enter_starts_with_it() {
    let mut game = Game::new();
    assert_eq!(game.character(), Character::Nico);
    let right = Input {
        right: true,
        ..NO_INPUT
    };
    game.step(&right);
    assert_eq!(game.character(), Character::Lola);
    game.step(&right);
    assert_eq!(game.character(), Character::Lola, "held key is one edge");
    game.step(&NO_INPUT);
    game.step(&Input {
        left: true,
        ..NO_INPUT
    });
    assert_eq!(game.character(), Character::Nico);
    game.step(&NO_INPUT);
    game.step(&right);
    game.step(&press_start());
    assert_eq!(game.world().unwrap().player().character(), Character::Lola);
}

#[test]
fn autopilot_dashes_as_lola_and_never_as_nico() {
    for (who, dashes) in [(Character::Lola, true), (Character::Nico, false)] {
        let mut game = Game::new();
        game.set_character(who);
        game.step(&press_start());
        let mut bot = Autopilot::default();
        let mut started = 0;
        for _ in 0..(world::TIME_LIMIT_SECS as f32 / TICK) as usize {
            let input = bot.input(game.world().unwrap());
            game.step(&input);
            started += game
                .drain_events()
                .iter()
                .filter(|e| matches!(e, GameEvent::DashStarted { .. }))
                .count();
            if game.screen() != Screen::Playing {
                break;
            }
        }
        assert_eq!(game.screen(), Screen::LevelComplete, "{who:?} finishes");
        assert_eq!(started > 0, dashes, "{who:?} dashed {started} times");
    }
}
