//! End-to-end: a simple bot plays the shipped level from the title screen to
//! the victory screen through [`Game::step`] alone.
//!
//! The bot only sees what a player sees (tiles, enemies, its own state) and
//! follows a few reflexes: walk right; jump at a gap, a wall, spikes or an
//! enemy just ahead; hold jump until the top of the jump; stand still while
//! a hopper ahead is winding up or in the air, and leap at one that has just
//! landed; never leap at an enemy when the jump would come down in a pit or
//! on spikes (back off instead); before jumping a gap or spikes, wait (a few
//! seconds at most) for a walker to leave the landing zone. It never runs
//! and never steers in the air. A level this bot can finish is a level a person can finish.

use super::*;
use crate::game::physics::tile_coord;

/// How far past the front foot the bot looks for the end of the ground.
const GAP_LOOKAHEAD: f32 = 6.0;
/// How far ahead a wall makes the bot jump.
const WALL_LOOKAHEAD: f32 = 10.0;
/// How close (front foot to enemy) a walker makes the bot jump.
const ENEMY_LOOKAHEAD: f32 = 44.0;
/// How close a resting hopper makes the bot leap at it.
const HOPPER_LEAP: f32 = 110.0;
/// How far ahead a winding-up or airborne hopper makes the bot wait.
const HOPPER_CAUTION: f32 = 6.5 * TILE;
/// Where a gap jump comes down, measured from the front foot.
const LANDING_ZONE: (f32, f32) = (40.0, 200.0);
/// The longest the bot waits for a landing zone to clear (4 s).
const PATIENCE_TICKS: u32 = 480;
/// Where a jump from walking (or standing) can come down, from the front
/// foot: sampled every half tile.
const JUMP_REACH: [f32; 6] = [70.0, 86.0, 102.0, 118.0, 134.0, 150.0];

/// The first thing below `row` in the column at `x` can be stood on (not a
/// pit, not spikes).
fn safe_column(level: &Level, x: f32, row: i32) -> bool {
    let tx = tile_coord(x);
    (row..level.height())
        .map(|ty| level.tile(tx, ty))
        .find(|t| *t != Tile::Air)
        .is_some_and(Tile::supports)
}

#[derive(Default)]
pub(super) struct Autopilot {
    holding_jump: bool,
    waited: u32,
}

impl Autopilot {
    pub(super) fn input(&mut self, world: &World) -> Input {
        let p = world.player();
        if p.is_dead() {
            self.holding_jump = false;
            return Input::default();
        }
        let mut input = Input {
            right: true,
            ..Input::default()
        };
        if self.holding_jump {
            if p.on_ground() || p.velocity().y >= 0.0 {
                // Let go at the top of the jump, and for at least one step
                // before any new press.
                self.holding_jump = false;
            } else {
                input.jump = true;
            }
            return input;
        }
        if !p.on_ground() {
            return input;
        }

        let level = world.level();
        let b = p.aabb();
        let front = b.right();
        let feet_row = tile_coord(b.bottom() - 1.0);
        let head_row = tile_coord(b.top());

        let gap = !level.supports(tile_coord(front + GAP_LOOKAHEAD), feet_row + 1);
        let wall_col = tile_coord(front + WALL_LOOKAHEAD);
        let wall = (head_row..=feet_row).any(|ty| level.is_solid(wall_col, ty));
        let spikes = [4.0, 16.0, 28.0]
            .iter()
            .any(|d| level.tile(tile_coord(front + d), feet_row) == Tile::Spikes);
        // An enemy ahead within `reach`, at about the player's height.
        let ahead = |e: &Enemy, reach: f32| {
            let a = e.aabb();
            e.is_harmful()
                && a.left() - front < reach
                && a.right() > b.left()
                && a.bottom() > b.top() - TILE
                && a.top() < b.bottom() + 4.0
        };
        let mut wait = false;
        let mut leap = false;
        for e in world.enemies() {
            match (e.kind(), e.state()) {
                (EnemyKind::Hopper, EnemyState::Hopping) => {
                    // However high it is: it is coming down.
                    let a = e.aabb();
                    wait |= a.left() - front < HOPPER_CAUTION
                        && a.right() > b.left() - TILE
                        && a.top() < b.bottom() + 4.0;
                }
                (EnemyKind::Hopper, EnemyState::Crouching { .. }) => {
                    if ahead(e, ENEMY_LOOKAHEAD) {
                        leap = true;
                    } else {
                        wait |= ahead(e, HOPPER_CAUTION);
                    }
                }
                (EnemyKind::Hopper, _) => leap |= ahead(e, HOPPER_LEAP),
                (EnemyKind::Walker, _) => leap |= ahead(e, ENEMY_LOOKAHEAD),
            }
        }
        if wait && !gap && !spikes {
            input.right = false;
            return input;
        }
        if leap && !gap && !spikes && !wall {
            let safe = JUMP_REACH
                .iter()
                .all(|d| safe_column(level, front + d, feet_row));
            if !safe {
                input.right = false;
                input.left = true;
                return input;
            }
        }
        let landing_busy = world.enemies().iter().any(|e| {
            let a = e.aabb();
            e.kind() == EnemyKind::Walker
                && e.is_harmful()
                && a.right() > front + LANDING_ZONE.0
                && a.left() < front + LANDING_ZONE.1
                && a.top() >= b.bottom() - TILE
        });
        if (gap || spikes) && !leap && landing_busy && self.waited < PATIENCE_TICKS {
            self.waited += 1;
            input.right = false;
            return input;
        }
        self.waited = 0;
        if gap || wall || spikes || leap {
            input.jump = true;
            input.jump_pressed = true;
            self.holding_jump = true;
        }
        input
    }
}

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
