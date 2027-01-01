//! A simple bot that plays a level through [`Input`] alone, the way a person
//! would: it sees only what a player sees (tiles, enemies, its own state).
//!
//! It follows a few reflexes: walk right; jump at a gap, a wall, spikes or an
//! enemy just ahead; hold jump until the top of the jump; stand still while
//! a hopper ahead is winding up or in the air, and leap at one that has just
//! landed; never leap at an enemy when the jump would come down in a pit or
//! on spikes (back off instead); before jumping a gap or spikes, wait (a few
//! seconds at most) for a walker to leave the landing zone. It never runs
//! and never steers in the air.
//!
//! Two users: the end-to-end test that proves level 1 can be finished (a
//! level this bot can finish is a level a person can finish), and the
//! frontend's `--autoplay` demo, which is how the README's gameplay
//! screenshots are made.

use super::character::DASH_DISTANCE;
use super::physics::tile_coord;
use super::{Character, Enemy, EnemyKind, EnemyState, Input, Level, Tile, World, TILE};

/// How far ahead an enemy makes the bot send Lola's cat.
const CAT_CALL_RANGE: f32 = 6.0 * TILE;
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

/// The cat is ready and there is an enemy ahead, near the player's height.
fn wants_cat(world: &World) -> bool {
    let b = world.player().aabb();
    !world.player().is_dead()
        && world.familiar().is_some_and(|cat| cat.is_ready())
        && world.enemies().iter().any(|e| {
            let c = e.aabb().center();
            let dx = (c.x - b.center_x()) * world.player().facing().sign();
            e.is_harmful()
                && (0.0..CAT_CALL_RANGE).contains(&dx)
                && (c.y - b.center_y()).abs() < TILE
        })
}

/// The bot's memory between steps. Start one per run.
#[derive(Debug, Default)]
pub struct Autopilot {
    holding_jump: bool,
    waited: u32,
}

impl Autopilot {
    /// The input for the next step of `world`.
    pub fn input(&mut self, world: &World) -> Input {
        Input {
            familiar_pressed: wants_cat(world),
            ..self.steer(world)
        }
    }

    fn steer(&mut self, world: &World) -> Input {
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
        } else if p.character() == Character::Lola {
            // Dash only along a long, plain stretch: the dash is flat, ends
            // at run speed and is no shield, so nothing may be in reach.
            let reach = DASH_DISTANCE + 96.0;
            let clear = (0..=(reach / 16.0) as i32).all(|i| {
                let x = front + i as f32 * 16.0;
                let col = tile_coord(x);
                level.supports(col, feet_row + 1)
                    && level.tile(col, feet_row) != Tile::Spikes
                    && (head_row..=feet_row).all(|ty| !level.is_solid(col, ty))
            });
            let enemies_clear = world.enemies().iter().all(|e| {
                let a = e.aabb();
                !(e.is_harmful() && a.right() > b.left() && a.left() - front < reach + TILE)
            });
            input.dash_pressed = clear && enemies_clear;
        }
        input
    }
}
