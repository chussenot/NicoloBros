//! A bot that plays any level through [`Input`] alone.
//!
//! It searches: from the world as it is, it tries holding each set of keys
//! for a tenth of a second, in copies of the world, then again from the most
//! promising of the results, and so on (A*, over the real physics, enemies
//! and boss included). What makes a result promising is the time spent and the
//! distance left to the exit, counted in tiles *around* walls, so it finds its
//! way up a shaft as well as across a meadow. When it has looked far enough it
//! plays the keys that led to the best place where it stands safely, and
//! searches again from there. The simulation is deterministic, so what it saw
//! is what happens.
//!
//! Two users: the tests that prove every shipped level can be finished, and
//! the frontend's `--autoplay` demo, which makes the README's screenshots.
//! Seeing the future makes the bot a fair judge of what is possible, not of
//! what is comfortable: `tests/reach.rs` checks the margins people need.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet, VecDeque};

use super::character::DASH_DISTANCE;
use super::level::{Cell, Level, Tile, TILE};
use super::physics::tile_coord;
use super::player::WALK_SPEED;
use super::world::{World, WorldStatus};
use super::{Character, Input, TICK};

/// Steps each set of keys is held (0.1 s).
const HOLD_TICKS: u32 = 12;
/// Results looked at in one search.
const SEARCH: usize = 400;
/// In a boss fight, where waiting well is half of it.
const SEARCH_FIGHT: usize = 1600;
/// At most, when it gets nowhere with fewer.
const SEARCH_MAX: usize = 12_800;
/// How far ahead a search looks during a boss fight, in steps.
const FIGHT_AHEAD: u32 = 360;
/// How much the distance left counts against the time spent. Above 1 it
/// heads for the exit first and looks for shortcuts last.
const HASTE: f32 = 2.0;
/// What a lost heart is worth, in steps.
const HEART: f32 = 900.0;
/// What one of the boss's hits is worth, in steps.
const BOSS_HIT: f32 = 2000.0;

/// Keys held for [`HOLD_TICKS`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Keys {
    dir: i8,
    jump: bool,
    /// Jump pressed again, off a wall.
    off_wall: bool,
    /// Nico's slam, onto cracked blocks.
    slam: bool,
}

const CHOICES: [Keys; 10] = [
    keys(1, false),
    keys(1, true),
    keys(0, false),
    keys(0, true),
    keys(-1, false),
    keys(-1, true),
    off_wall(1),
    off_wall(0),
    off_wall(-1),
    Keys {
        slam: true,
        ..keys(0, false)
    },
];

const fn keys(dir: i8, jump: bool) -> Keys {
    Keys {
        dir,
        jump,
        off_wall: false,
        slam: false,
    }
}

const fn off_wall(dir: i8) -> Keys {
    Keys {
        off_wall: true,
        ..keys(dir, true)
    }
}

/// Tiles to the exit from every cell, around walls; [`FAR`] where there is no
/// way.
#[derive(Clone, Debug)]
struct Field {
    width: i32,
    height: i32,
    tiles: Vec<u16>,
}

const FAR: u16 = 9999;

impl Field {
    /// `secret`: false walls may be walked through.
    /// `slam`: and so may cracked blocks, from above.
    /// Gates count as open: a field is kept while they move.
    fn to(level: &Level, target: Cell, secret: bool, slam: bool) -> Field {
        let (width, height) = (level.width(), level.height());
        let mut field = Field {
            width,
            height,
            tiles: vec![FAR; (width * height) as usize],
        };
        let open = |c: Cell| {
            c.x >= 0
                && c.y >= 0
                && c.x < width
                && c.y < height
                && match level.tile(c.x, c.y) {
                    Tile::Gate => true,
                    Tile::Cracked => slam,
                    _ => !level.is_solid(c.x, c.y),
                }
                && level.tile(c.x, c.y) != Tile::Spikes
                && (secret || level.tile(c.x, c.y) != Tile::Hidden)
        };
        let mut queue = VecDeque::from([target]);
        field.tiles[(target.y * width + target.x) as usize] = 0;
        while let Some(c) = queue.pop_front() {
            let next = field.tiles[(c.y * width + c.x) as usize] + 1;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = Cell::new(c.x + dx, c.y + dy);
                // A plank is a floor from above: no way down through it.
                let through_plank = dy == -1 && level.tile(c.x, c.y).is_one_way();
                // Into a cracked block from above only: n is where he comes from.
                let sideways = dy != -1 && level.tile(c.x, c.y) == Tile::Cracked;
                if open(n) && !through_plank && !sideways {
                    let at = (n.y * width + n.x) as usize;
                    if field.tiles[at] == FAR {
                        field.tiles[at] = next;
                        queue.push_back(n);
                    }
                }
            }
        }
        field
    }

    /// Distance from the point (`x`, `y`), in pixels, smooth within a tile.
    fn distance(&self, x: f32, y: f32) -> f32 {
        let at = |tx: i32, ty: i32| -> u16 {
            if tx < 0 || tx >= self.width || ty >= self.height {
                return FAR;
            }
            self.tiles[(ty.max(0) * self.width + tx) as usize]
        };
        let (tx, ty) = (tile_coord(x), tile_coord(y));
        let above = (-ty).max(0) as f32;
        let here = f32::from(at(tx, ty)) + above;
        let within = x / TILE - tx as f32 - 0.5;
        // Lean toward the side the way leads to.
        let lean = if at(tx + 1, ty) < at(tx, ty) {
            -within
        } else if at(tx - 1, ty) < at(tx, ty) {
            within
        } else {
            0.0
        };
        (here + lean) * TILE
    }
}

/// A place the search got to.
struct Node {
    world: World,
    /// Where from, and the keys held since.
    from: Option<(usize, Keys)>,
    ticks: u32,
    /// Lower is better: what is left to do, in steps.
    left: f32,
}

/// The bot's memory between steps. Start one per run.
#[derive(Clone, Debug, Default)]
pub struct Autopilot {
    secret: bool,
    field: Option<Field>,
    /// Keys still to hold, and for how many steps the first has been.
    plan: VecDeque<Keys>,
    held: u32,
    /// Results the next search may look at; 0 is [`SEARCH`].
    search: usize,
}

impl Autopilot {
    /// A bot that heads for the secret exit (for the goal if there is none).
    pub fn for_secret() -> Self {
        Self {
            secret: true,
            ..Self::default()
        }
    }

    /// The input for the next step of `world`.
    pub fn input(&mut self, world: &World) -> Input {
        if world.player().is_dead() || world.status() != WorldStatus::Playing {
            self.plan.clear();
            self.held = 0;
            return Input::default();
        }
        if self.held == HOLD_TICKS {
            self.held = 0;
            self.plan.pop_front();
        }
        if self.plan.is_empty() {
            self.think(world);
        }
        let keys = self.plan.front().copied().unwrap_or_default();
        self.held += 1;
        press(world, keys, self.held == 1)
    }

    fn think(&mut self, world: &World) {
        let secret = self.secret;
        let field = self.field.get_or_insert_with(|| {
            let level = world.level();
            let secret = level.secret_cell().filter(|_| secret);
            let target = secret.or(level.goal_cell()).unwrap_or(level.player_start());
            let slam = world.player().character() == Character::Nico;
            Field::to(level, target, secret.is_some(), slam)
        });
        let fighting = world.boss().is_some_and(|b| b.is_fighting());
        let least = if fighting { SEARCH_FIGHT } else { SEARCH };
        let budget = self.search.max(least);
        let hearts = world.hearts();
        let hits = hits_left(world);

        let start = Node {
            world: world.clone(),
            from: None,
            ticks: 0,
            left: left(world, field, hearts),
        };
        let here = start.left;
        let mut nodes = vec![start];
        let mut seen = HashSet::from([signature(world, 0)]);
        let mut queue = BinaryHeap::from([(Reverse(0_i64), 0_usize)]);
        // The best place to stand so far, and its rank (higher is better).
        let mut best: Option<(f32, usize)> = None;
        let mut events = Vec::new();
        'search: while let Some((_, at)) = queue.pop() {
            if nodes.len() >= budget {
                break;
            }
            if fighting && nodes[at].ticks >= FIGHT_AHEAD {
                break;
            }
            for keys in CHOICES {
                let from = &nodes[at];
                let airborne = !from.world.player().on_ground();
                let rising = from.world.player().velocity().y < 0.0;
                let held = from.from.is_some_and(|(_, k)| k.jump);
                // Jump does something from the ground, held on the way up, or
                // pressed again off a wall; a slam, over a cracked block.
                let useful = if keys.slam {
                    over_cracked_block(&from.world)
                } else if keys.off_wall {
                    from.world.player().can_rebound()
                } else {
                    !keys.jump || !airborne || rising && held
                };
                if !useful {
                    continue;
                }
                let mut copy = from.world.clone();
                let ticks = from.ticks + HOLD_TICKS;
                for t in 0..HOLD_TICKS {
                    copy.step(&press(&copy, keys, t == 0), &mut events);
                    events.clear();
                }
                let done = copy.status() == WorldStatus::Complete;
                if copy.player().is_dead() || copy.status() == WorldStatus::GameOver {
                    continue;
                }
                if !done && !seen.insert(signature(&copy, ticks)) {
                    continue;
                }
                let left = left(&copy, field, hearts);
                let hit = hits_left(&copy) < hits;
                let safe = copy.player().on_ground();
                nodes.push(Node {
                    world: copy,
                    from: Some((at, keys)),
                    ticks,
                    left,
                });
                let node = nodes.len() - 1;
                if done || hit {
                    best = Some((0.0, node));
                    break 'search;
                }
                // In a fight, what counts is to be there for the next opening.
                let rank = if fighting { ticks as f32 - left } else { -left };
                if safe && best.is_none_or(|(r, _)| rank > r) {
                    best = Some((rank, node));
                }
                let cost = if fighting {
                    left - ticks as f32
                } else {
                    left * HASTE + ticks as f32
                };
                queue.push((Reverse((cost * 16.0) as i64), node));
            }
        }

        // Nowhere better within reach: look further next time.
        let got_on = best.is_some_and(|(_, n)| fighting || nodes[n].left < here - 8.0);
        self.search = if got_on {
            SEARCH
        } else {
            (budget * 2).min(SEARCH_MAX)
        };
        self.plan.clear();
        if !got_on && budget < SEARCH_MAX {
            return self.think(world);
        }
        let mut at = best.map_or(0, |(_, n)| n);
        while let Some((from, keys)) = nodes[at].from {
            self.plan.push_front(keys);
            at = from;
        }
        if self.plan.is_empty() {
            self.plan.push_back(Keys::default());
        }
        // A fight is worth a second look halfway.
        if fighting {
            self.plan.truncate(self.plan.len().div_ceil(2));
        }
    }
}

fn hits_left(world: &World) -> u32 {
    world
        .boss()
        .filter(|b| !b.is_defeated())
        .map_or(0, |b| b.hp())
}

/// Steps of work left, more or less: the way to go, the boss to beat, and the
/// hearts it cost so far.
fn left(world: &World, field: &Field, hearts: u32) -> f32 {
    let c = world.player().center();
    let hurt = hearts.saturating_sub(world.hearts()) as f32 * HEART;
    let boss = hits_left(world) as f32 * BOSS_HIT;
    let pixels = match world.boss().filter(|b| b.is_fighting()) {
        Some(boss) => {
            // Close in on an opening; otherwise keep a jump's distance.
            let gap = (c.x - boss.aabb().center_x()).abs();
            if boss.can_be_stomped() {
                gap * 0.5
            } else {
                (gap - 5.0 * TILE).abs() * 0.5
            }
        }
        None => field.distance(c.x, c.y),
    };
    pixels / (WALK_SPEED * TICK) + hurt + boss
}

/// Two results this alike are one: only the first is followed up.
fn signature(world: &World, ticks: u32) -> (i32, i32, i32, i32, [bool; 3], u32, u32, usize) {
    let player = world.player();
    let (c, v) = (player.center(), player.velocity());
    let fighting = world.boss().is_some_and(|b| b.is_fighting());
    (
        (c.x / 12.0) as i32,
        (c.y / 12.0) as i32,
        (v.x / 80.0).round() as i32,
        (v.y / 160.0).round() as i32,
        [
            player.on_ground(),
            player.can_rebound(),
            // A way may have opened, here and below.
            world.gates_open(),
        ],
        // Waiting is a move too: enemies go by meanwhile.
        ticks / if fighting { 48 } else { 96 },
        world.hearts(),
        world.blocks_broken(),
    )
}

/// The input for `keys`; `first` on the step they go down.
fn press(world: &World, keys: Keys, first: bool) -> Input {
    let right = keys.dir > 0;
    Input {
        left: keys.dir < 0,
        right,
        jump: keys.jump,
        jump_pressed: keys.jump && first && (keys.off_wall || world.player().on_ground()),
        dash_pressed: first && right && !keys.jump && can_dash(world),
        slam_pressed: first && keys.slam,
        familiar_pressed: first && wants_cat(world),
        ..Input::default()
    }
}

/// Nico is in the air and a slam from here would break something.
fn over_cracked_block(world: &World) -> bool {
    let (player, level) = (world.player(), world.level());
    if player.character() != Character::Nico || player.on_ground() || player.is_slamming() {
        return false;
    }
    let (col, feet) = (tile_coord(player.center().x), tile_coord(player.feet().y));
    (feet..level.height())
        .find(|row| level.supports(col, *row))
        .is_some_and(|row| level.tile(col, row) == Tile::Cracked)
}

/// The cat is ready and would find an enemy.
fn wants_cat(world: &World) -> bool {
    world.familiar().is_some_and(|cat| {
        cat.is_ready() && cat.sees_enemy(world.level(), world.player(), world.enemies())
    })
}

/// Lola dashes only along a long, plain stretch: the dash is flat and is no shield,
/// so nothing may be in reach. It ends at full speed, and the stretch leaves room to
/// brake from it (60 px).
fn can_dash(world: &World) -> bool {
    let player = world.player();
    if player.character() != Character::Lola
        || !player.on_ground()
        || world.boss().is_some_and(|b| b.is_fighting())
    {
        return false;
    }
    let level = world.level();
    let body = player.aabb();
    let front = body.right();
    let (head, feet) = (tile_coord(body.top()), tile_coord(body.bottom() - 1.0));
    let reach = DASH_DISTANCE + 96.0;
    let clear = (0..=(reach / 16.0) as i32).all(|i| {
        let col = tile_coord(front + i as f32 * 16.0);
        level.supports(col, feet + 1)
            && !matches!(level.tile(col, feet + 1), Tile::Ice | Tile::Spring)
            && level.tile(col, feet) != Tile::Spikes
            && (head..=feet).all(|ty| !level.is_solid(col, ty))
    });
    clear
        && world.enemies().iter().all(|e| {
            let a = e.aabb();
            !(e.is_harmful() && a.right() > body.left() && a.left() - front < reach + TILE)
        })
}
