//! End-to-end: the [`Autopilot`] bot plays the shipped level from the title
//! screen to the victory screen through [`Game::step`] alone. A level this
//! bot can finish is a level a person can finish.

use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::physics::tile_coord;

/// What happened in one autopilot run.
#[derive(Debug, PartialEq)]
struct Outcome {
    screen: Screen,
    ticks: u64,
    score: u32,
    coins: u32,
    lives: u32,
    deaths: usize,
    hurts: usize,
    stomps: usize,
    events: Vec<GameEvent>,
    furthest_x: f32,
}

fn play_level1(limit_secs: u32) -> Outcome {
    let mut game = Game::new();
    game.step(&press_start());
    assert_eq!(game.screen(), Screen::Playing);
    let mut bot = Autopilot::default();
    let mut events = Vec::new();
    let mut furthest_x = 0.0_f32;
    let limit = (limit_secs as f32 / TICK) as usize;
    for _ in 0..limit {
        let input = bot.input(game.world().unwrap());
        game.step(&input);
        events.extend(game.drain_events());
        furthest_x = furthest_x.max(game.world().unwrap().player().aabb().x);
        if game.screen() != Screen::Playing {
            break;
        }
    }
    let world = game.world().unwrap();
    let count = |want: fn(&GameEvent) -> bool| events.iter().filter(|e| want(e)).count();
    Outcome {
        screen: game.screen(),
        ticks: world.tick(),
        score: world.score(),
        coins: world.coin_count(),
        lives: world.lives(),
        deaths: count(|e| *e == GameEvent::PlayerDied),
        hurts: count(|e| *e == GameEvent::PlayerHurt),
        stomps: count(|e| matches!(e, GameEvent::EnemyStomped { .. })),
        furthest_x,
        events,
    }
}

#[test]
fn autopilot_completes_level1() {
    let out = play_level1(world::TIME_LIMIT_SECS);
    let summary = format!(
        "screen {:?} after {:.1} s: furthest x {:.0} px (tile {}), score {}, coins {}, \
         lives {}, deaths {}, hurts {}, stomps {}",
        out.screen,
        out.ticks as f32 * TICK,
        out.furthest_x,
        tile_coord(out.furthest_x),
        out.score,
        out.coins,
        out.lives,
        out.deaths,
        out.hurts,
        out.stomps
    );
    println!("{summary}");
    assert_eq!(out.screen, Screen::LevelComplete, "{summary}");
    assert_eq!(
        out.events.last(),
        Some(&GameEvent::LevelComplete),
        "{summary}"
    );
    assert!(
        out.ticks as f32 * TICK < world::TIME_LIMIT_SECS as f32,
        "{summary}"
    );
    assert_eq!(
        out.deaths, 0,
        "the bot finishes on its first life: {summary}"
    );
    assert!(out.stomps >= 1, "met an enemy head-on: {summary}");
    assert!(out.coins >= 10, "{summary}");
    assert!(
        out.events.contains(&GameEvent::CheckpointReached {
            x: Level::level1().checkpoint_cells()[0].floor().x,
            y: Level::level1().checkpoint_cells()[0].floor().y,
        }),
        "{summary}"
    );
}

#[test]
fn the_simulation_is_deterministic() {
    let a = play_level1(30);
    let b = play_level1(30);
    assert_eq!(a, b);
}

/// Level 1 must stay finishable at a steady pace, not merely before the clock
/// runs out. Recorded run: LevelComplete at tick 6267 (52.2 s of the 300 s
/// level clock). The budget is 7500 ticks (62.5 s), a 1233-tick (~19.7 %)
/// margin over the recording: room for small level or bot tweaks, but a
/// regression that slows the run by a fifth fails here long before the
/// level timer would.
const LEVEL1_TICK_BUDGET: u64 = 7500;

#[test]
fn autopilot_finishes_level1_within_its_tick_budget() {
    let out = play_level1(world::TIME_LIMIT_SECS);
    assert_eq!(out.screen, Screen::LevelComplete);
    assert!(
        out.ticks <= LEVEL1_TICK_BUDGET,
        "finished at tick {}, budget {LEVEL1_TICK_BUDGET}",
        out.ticks
    );
}
