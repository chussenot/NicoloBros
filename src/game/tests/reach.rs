//! Static check that the shipped level has no progression blockers.
//!
//! Builds a graph of the places the player can stand (one node per tile
//! cell with ground under it) and connects them by actually running the
//! player's physics from each one: walking, walking off, and jumps with a
//! few hold lengths and amounts of steering. Then it asserts that the goal is
//! reachable from the start, the checkpoint lies on the way, nothing
//! reachable is a dead end, and every coin is touched by some move the
//! player survives.
//!
//! The margins are built in: every move is made at WALK speed (never
//! running) and every jump takes off from the middle of a tile, a good 27 px
//! before the last moment a player could jump from that ledge. Each hero is
//! checked alone, without techniques. Enemies are ignored here; the autopilot
//! test plays through them.

use std::collections::{HashMap, HashSet, VecDeque};

use super::*;
use crate::game::physics::tile_coord;
use crate::game::player::WALK_SPEED;

/// A place to stand: the cell the feet are in (the one above the ground tile).
type Spot = Cell;

fn standable(level: &Level, c: Spot) -> bool {
    c.x >= 0
        && c.x < level.width()
        && c.y >= 0
        && c.y < level.height()
        && !level.is_solid(c.x, c.y)
        && level.tile(c.x, c.y) != Tile::Spikes
        && level.supports(c.x, c.y + 1)
}

fn touches_spikes(level: &Level, b: Aabb) -> bool {
    let (c0, c1) = b.tile_cols();
    let (r0, r1) = b.tile_rows();
    (r0..=r1).any(|ty| {
        (c0..=c1).any(|tx| {
            level.tile(tx, ty) == Tile::Spikes
                && b.overlaps(&Aabb::new(
                    tx as f32 * TILE + 4.0,
                    ty as f32 * TILE + TILE * 0.5,
                    TILE - 8.0,
                    TILE * 0.5,
                ))
        })
    })
}

/// The spot a grounded player stands on: the supporting column nearest to
/// their centre.
fn support_spot(level: &Level, p: &Player) -> Option<Spot> {
    let b = p.aabb();
    let row = tile_coord(b.bottom() - 1.0);
    let (c0, c1) = b.tile_cols();
    let center = tile_coord(b.center_x());
    let mut cols: Vec<i32> = (c0..=c1).collect();
    cols.sort_by_key(|c| (c - center).abs());
    cols.into_iter()
        .map(|x| Cell::new(x, row))
        .find(|&c| standable(level, c))
}

#[derive(Clone, Copy, Debug)]
struct Move {
    dir: f32,
    /// Already walking when the move starts.
    moving: bool,
    /// Ticks jump is held; 0 = no jump (walk, or walk off a ledge).
    jump_ticks: u32,
    /// Ticks the direction is held.
    steer_ticks: u32,
}

fn moves() -> Vec<Move> {
    let mut out = Vec::new();
    for dir in [-1.0, 1.0] {
        for moving in [false, true] {
            out.push(Move {
                dir,
                moving,
                jump_ticks: 0,
                steer_ticks: u32::MAX,
            });
            for jump_ticks in [10, u32::MAX] {
                for steer_ticks in [u32::MAX, 0, 14, 28] {
                    out.push(Move {
                        dir,
                        moving,
                        jump_ticks,
                        steer_ticks,
                    });
                }
            }
        }
    }
    out
}

/// Where `m` from `from` ends up standing, if it survives, and the coins
/// (indices into `coins`) it touched on the way.
fn simulate(
    level: &Level,
    hero: Character,
    coins: &[Aabb],
    from: Spot,
    m: Move,
) -> Option<(Spot, Vec<usize>)> {
    let mut touched = Vec::new();
    let mut p = Player::spawn_as(from.floor(), hero);
    if m.moving {
        p.vel.x = m.dir * WALK_SPEED;
    }
    let mut events = Vec::new();
    let mut airborne = false;
    for t in 0..360u32 {
        let steer = t < m.steer_ticks;
        let input = Input {
            left: steer && m.dir < 0.0,
            right: steer && m.dir > 0.0,
            jump: t < m.jump_ticks,
            jump_pressed: t == 0 && m.jump_ticks > 0,
            ..Input::default()
        };
        p.update(level, 0, &input, &mut events);
        let body = p.aabb();
        if touches_spikes(level, body) || body.top() > level.height_px() {
            return None;
        }
        for (i, c) in coins.iter().enumerate() {
            if body.overlaps(c) && !touched.contains(&i) {
                touched.push(i);
            }
        }
        if !p.on_ground() {
            airborne = true;
            continue;
        }
        let here = support_spot(level, &p);
        if airborne || here != Some(from) {
            return here.map(|h| (h, touched));
        }
        if t > 4 && p.velocity().x == 0.0 {
            return None; // against a wall, going nowhere
        }
    }
    None
}

pub(super) struct Graph {
    pub(super) reached: HashSet<Spot>,
    edges: HashMap<Spot, Vec<Spot>>,
    /// Coins (indices into the level's coin list) some surviving move touches.
    pub(super) coins: HashSet<usize>,
}

/// Everywhere `hero` can stand, from `start`.
pub(super) fn explore(level: &Level, hero: Character, start: Spot) -> Graph {
    let moves = moves();
    let coin_boxes: Vec<Aabb> = World::new(level.clone())
        .coins()
        .iter()
        .map(Coin::aabb)
        .collect();
    let mut reached = HashSet::from([start]);
    let mut edges: HashMap<Spot, Vec<Spot>> = HashMap::new();
    let mut coins = HashSet::new();
    let mut queue = VecDeque::from([start]);
    while let Some(s) = queue.pop_front() {
        let out = edges.entry(s).or_default();
        for &m in &moves {
            if let Some((n, touched)) = simulate(level, hero, &coin_boxes, s, m) {
                coins.extend(touched);
                if !out.contains(&n) {
                    out.push(n);
                }
                if reached.insert(n) {
                    queue.push_back(n);
                }
            }
        }
    }
    Graph {
        reached,
        edges,
        coins,
    }
}

/// Spots from which `target` can be reached, following `edges` backwards.
pub(super) fn can_reach(graph: &Graph, target: Spot) -> HashSet<Spot> {
    let mut back: HashMap<Spot, Vec<Spot>> = HashMap::new();
    for (from, tos) in &graph.edges {
        for to in tos {
            back.entry(*to).or_default().push(*from);
        }
    }
    let mut seen = HashSet::from([target]);
    let mut queue = VecDeque::from([target]);
    while let Some(s) = queue.pop_front() {
        for &prev in back.get(&s).map(Vec::as_slice).unwrap_or(&[]) {
            if seen.insert(prev) {
                queue.push_back(prev);
            }
        }
    }
    seen
}

#[test]
fn level1_goal_is_reachable_at_walking_speed_with_no_dead_ends() {
    for hero in Character::ALL {
        check_level1(hero);
    }
}

fn check_level1(hero: Character) {
    let level = Level::level1();
    let start = level.player_start();
    let goal = level.goal_cell().expect("a goal");
    let graph = explore(&level, hero, start);
    let edge_count: usize = graph.edges.values().map(Vec::len).sum();
    println!(
        "reachability: {} spots, {} moves between them",
        graph.reached.len(),
        edge_count
    );
    assert!(
        graph.reached.len() > 150,
        "explored most of the level: {} spots",
        graph.reached.len()
    );
    assert!(
        graph.reached.contains(&goal),
        "goal unreachable; furthest spot reached: {:?}",
        graph.reached.iter().max_by_key(|c| c.x)
    );
    for cp in level.checkpoint_cells() {
        assert!(graph.reached.contains(cp), "checkpoint {cp:?} unreachable");
    }
    let to_goal = can_reach(&graph, goal);
    let mut stuck: Vec<_> = graph.reached.difference(&to_goal).collect();
    stuck.sort_by_key(|c| (c.x, c.y));
    assert!(
        stuck.is_empty(),
        "dead ends (reachable, no way on): {stuck:?}"
    );
    let missed: Vec<Cell> = level
        .coin_cells()
        .iter()
        .enumerate()
        .filter(|(i, _)| !graph.coins.contains(i))
        .map(|(_, c)| *c)
        .collect();
    assert!(missed.is_empty(), "coins nobody can reach: {missed:?}");
}

#[test]
fn reachability_check_catches_a_blocker() {
    // A five-tile pit is too wide to walk-jump from mid-tile: the check
    // must say so, or it proves nothing.
    let level = Level::parse(
        "\
......................
......................
......................
......................
..P..........C.....G..
########.....#########
########.....#########",
    )
    .unwrap();
    let graph = explore(&level, Character::Nico, level.player_start());
    assert!(!graph.reached.contains(&level.goal_cell().unwrap()));
    // While a three-tile pit is fine.
    let level = Level::parse(
        "\
......................
......................
......................
......................
..P..........C.....G..
##########...#########
##########...#########",
    )
    .unwrap();
    let graph = explore(&level, Character::Nico, level.player_start());
    assert!(graph.reached.contains(&level.goal_cell().unwrap()));
}
