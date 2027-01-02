//! Geometry and tile collision.
//!
//! Every moving thing (player, enemies) is an axis-aligned box moved through
//! the tile map by [`move_body`]: the motion of one step is split into
//! sub-steps no longer than [`MAX_SUBSTEP`] pixels, and each sub-step moves
//! along x then along y, resolving against solid tiles after each axis. A
//! sub-step is far shorter than a tile, so nothing can tunnel through a
//! one-tile floor or wall at any speed.

use super::level::{Level, TILE};

/// The longest distance, in pixels, a body moves along one axis before its
/// collisions are resolved.
pub const MAX_SUBSTEP: f32 = 4.0;

/// Tolerance used when turning an edge coordinate into a tile index, so a box
/// resting exactly on a tile boundary is not counted as inside the next tile.
const EPS: f32 = 0.01;

/// The sine, the same to the last bit on every machine. The standard library's is not.
pub(crate) fn sin(x: f32) -> f32 {
    libm::sinf(x)
}

/// A 2D vector in world units: pixels, or pixels per second. y grows downwards.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// Which way something looks. Sprites face right by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Facing {
    Left,
    Right,
}

impl Facing {
    /// -1 for left, +1 for right.
    pub fn sign(self) -> f32 {
        match self {
            Facing::Left => -1.0,
            Facing::Right => 1.0,
        }
    }

    pub fn flipped(self) -> Self {
        match self {
            Facing::Left => Facing::Right,
            Facing::Right => Facing::Left,
        }
    }
}

/// An axis-aligned box. `x`, `y` is the top-left corner, in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aabb {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Aabb {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// A box of size `w` x `h` standing with its bottom-centre on `feet`.
    pub fn standing_on(feet: Vec2, w: f32, h: f32) -> Self {
        Self::new(feet.x - w * 0.5, feet.y - h, w, h)
    }

    pub fn left(&self) -> f32 {
        self.x
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn top(&self) -> f32 {
        self.y
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn center_x(&self) -> f32 {
        self.x + self.w * 0.5
    }

    pub fn center_y(&self) -> f32 {
        self.y + self.h * 0.5
    }

    pub fn center(&self) -> Vec2 {
        Vec2::new(self.center_x(), self.center_y())
    }

    /// Bottom-centre: where the feet are.
    pub fn feet(&self) -> Vec2 {
        Vec2::new(self.center_x(), self.bottom())
    }

    /// The same box, `by` further out on every side.
    pub fn grown(&self, by: f32) -> Aabb {
        Aabb {
            x: self.x - by,
            y: self.y - by,
            w: self.w + 2.0 * by,
            h: self.h + 2.0 * by,
        }
    }

    /// True when the two boxes share some area (touching edges do not count).
    pub fn overlaps(&self, other: &Aabb) -> bool {
        self.x < other.right()
            && other.x < self.right()
            && self.y < other.bottom()
            && other.y < self.bottom()
    }

    /// The tile columns this box covers, inclusive.
    pub fn tile_cols(&self) -> (i32, i32) {
        (tile_coord(self.x), tile_coord(self.right() - EPS))
    }

    /// The tile rows this box covers, inclusive.
    pub fn tile_rows(&self) -> (i32, i32) {
        (tile_coord(self.y), tile_coord(self.bottom() - EPS))
    }
}

/// Which sides of a body were stopped by something solid during a move.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Collisions {
    pub left: bool,
    pub right: bool,
    /// Hit a ceiling.
    pub up: bool,
    /// Landed on a floor or a one-way platform.
    pub down: bool,
    /// The body's left edge as it landed: it may have slid on since.
    pub down_x: Option<f32>,
}

/// The tile index containing world coordinate `v` (either axis).
pub fn tile_coord(v: f32) -> i32 {
    (v / TILE).floor() as i32
}

/// Moves `body` by `vel * dt` through `level`, stopping at solid tiles.
///
/// Axis-separated: each sub-step moves along x and resolves, then along y and
/// resolves. A velocity component is zeroed when its axis is blocked. One-way
/// platforms stop only downward motion, and only for a body whose bottom was
/// at or above the platform's top before the sub-step.
pub fn move_body(level: &Level, body: &mut Aabb, vel: &mut Vec2, dt: f32) -> Collisions {
    let dx = vel.x * dt;
    let dy = vel.y * dt;
    let longest = dx.abs().max(dy.abs());
    let steps = if longest.is_finite() {
        ((longest / MAX_SUBSTEP).ceil() as u32).clamp(1, 1024)
    } else {
        1
    };
    let (sx, sy) = (dx / steps as f32, dy / steps as f32);
    let mut hit = Collisions::default();
    for _ in 0..steps {
        if sx != 0.0 && !hit.left && !hit.right && step_x(level, body, sx) {
            if sx > 0.0 {
                hit.right = true;
            } else {
                hit.left = true;
            }
        }
        if sy != 0.0 && !hit.up && !hit.down && step_y(level, body, sy) {
            if sy > 0.0 {
                hit.down = true;
                hit.down_x = Some(body.x);
            } else {
                hit.up = true;
            }
        }
    }
    if hit.left || hit.right {
        vel.x = 0.0;
    }
    if hit.up || hit.down {
        vel.y = 0.0;
    }
    hit
}

/// Moves along x by `dx` (shorter than a tile) and pushes the body out of
/// any solid tile in its leading column. Returns true when blocked.
fn step_x(level: &Level, body: &mut Aabb, dx: f32) -> bool {
    body.x += dx;
    let (r0, r1) = body.tile_rows();
    if dx > 0.0 {
        let tx = tile_coord(body.right() - EPS);
        if (r0..=r1).any(|ty| level.is_solid(tx, ty)) {
            body.x = tx as f32 * TILE - body.w;
            return true;
        }
    } else {
        let tx = tile_coord(body.x);
        if (r0..=r1).any(|ty| level.is_solid(tx, ty)) {
            body.x = (tx + 1) as f32 * TILE;
            return true;
        }
    }
    false
}

/// Moves along y by `dy` (shorter than a tile) and pushes the body out of a
/// floor (solid, or one-way when coming from above) or a ceiling. Returns
/// true when blocked.
fn step_y(level: &Level, body: &mut Aabb, dy: f32) -> bool {
    let old_bottom = body.bottom();
    body.y += dy;
    let (c0, c1) = body.tile_cols();
    if dy > 0.0 {
        let ty = tile_coord(body.bottom() - EPS);
        let top = ty as f32 * TILE;
        let from_above = old_bottom <= top + EPS;
        let lands = (c0..=c1)
            .any(|tx| level.is_solid(tx, ty) || (from_above && level.tile(tx, ty).is_one_way()));
        if lands {
            body.y = top - body.h;
            return true;
        }
    } else {
        let ty = tile_coord(body.y);
        if (c0..=c1).any(|tx| level.is_solid(tx, ty)) {
            body.y = (ty + 1) as f32 * TILE;
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::player::MAX_FALL_SPEED;
    use crate::game::TICK;

    fn level(map: &str) -> Level {
        Level::parse(map).expect("test map parses")
    }

    /// Steps `body` with constant velocity `vel` (gravity-free) `n` times and
    /// returns the collisions seen on the last step.
    fn run(level: &Level, body: &mut Aabb, vel: Vec2, n: usize) -> Collisions {
        let mut last = Collisions::default();
        for _ in 0..n {
            let mut v = vel;
            last = move_body(level, body, &mut v, TICK);
        }
        last
    }

    const ROOM: &str = "\
..........
..........
....#.....
..........
P.....#...
##########";

    #[test]
    fn walls_block_horizontal_motion() {
        let lv = level(ROOM);
        // Standing on the floor (row 5 is ground, top at y=160), left of the
        // wall at column 6.
        let mut body = Aabb::new(100.0, 130.0, 22.0, 30.0);
        let hit = run(&lv, &mut body, Vec2::new(300.0, 0.0), 120);
        assert!(hit.right, "the wall stopped the body");
        assert_eq!(
            body.right(),
            6.0 * TILE,
            "flush against the wall's left face"
        );
        let mut body = Aabb::new(250.0, 130.0, 22.0, 30.0);
        let hit = run(&lv, &mut body, Vec2::new(-300.0, 0.0), 120);
        assert!(hit.left);
        assert_eq!(
            body.left(),
            7.0 * TILE,
            "flush against the wall's right face"
        );
    }

    #[test]
    fn level_edges_are_walls() {
        let lv = level(ROOM);
        let mut body = Aabb::new(10.0, 130.0, 22.0, 30.0);
        run(&lv, &mut body, Vec2::new(-400.0, 0.0), 60);
        assert_eq!(body.left(), 0.0);
        // Even above the top of the map.
        let mut body = Aabb::new(10.0, -100.0, 22.0, 30.0);
        run(&lv, &mut body, Vec2::new(-400.0, 0.0), 60);
        assert_eq!(body.left(), 0.0);
        let mut body = Aabb::new(280.0, 0.0, 22.0, 30.0);
        run(&lv, &mut body, Vec2::new(400.0, 0.0), 60);
        assert_eq!(body.right(), lv.width_px());
    }

    #[test]
    fn ceiling_stops_upward_motion() {
        let lv = level(ROOM);
        // Under the block at column 4, row 2 (bottom face at y=96).
        let mut body = Aabb::new(4.0 * TILE + 5.0, 130.0, 22.0, 30.0);
        let mut vel = Vec2::new(0.0, -700.0);
        let mut hit = Collisions::default();
        for _ in 0..30 {
            hit = move_body(&lv, &mut body, &mut vel, TICK);
            if hit.up {
                break;
            }
        }
        assert!(hit.up, "the block stopped the body");
        assert_eq!(vel.y, 0.0, "upward velocity cancelled");
        assert_eq!(body.top(), 3.0 * TILE);
    }

    #[test]
    fn floor_lands_body() {
        let lv = level(ROOM);
        let mut body = Aabb::new(40.0, 20.0, 22.0, 30.0);
        let mut vel = Vec2::new(0.0, 500.0);
        let mut landed = false;
        for _ in 0..120 {
            if move_body(&lv, &mut body, &mut vel, TICK).down {
                landed = true;
                break;
            }
        }
        assert!(landed);
        assert_eq!(body.bottom(), 5.0 * TILE);
    }

    const ONE_WAY: &str = "\
..........
..........
...====...
..........
P.........
##########";

    #[test]
    fn one_way_platform_passes_from_below_and_lands_from_above() {
        let lv = level(ONE_WAY);
        let x = 3.0 * TILE + 10.0;
        // From below: rising through the platform (row 2) is not stopped.
        let mut body = Aabb::new(x, 130.0, 22.0, 30.0);
        let mut vel = Vec2::new(0.0, -600.0);
        for _ in 0..40 {
            let hit = move_body(&lv, &mut body, &mut vel, TICK);
            assert!(!hit.up, "a one-way platform is no ceiling");
        }
        assert!(body.bottom() < 2.0 * TILE, "went all the way through");
        // Now falling back down from above: it lands on top.
        let mut vel = Vec2::new(0.0, 400.0);
        let mut landed = false;
        for _ in 0..60 {
            if move_body(&lv, &mut body, &mut vel, TICK).down {
                landed = true;
                break;
            }
        }
        assert!(landed);
        assert_eq!(body.bottom(), 2.0 * TILE, "standing on the platform's top");
    }

    #[test]
    fn one_way_platform_does_not_block_sideways() {
        let lv = level(ONE_WAY);
        // Overlapping the platform row, moving right through it.
        let mut body = Aabb::new(2.0 * TILE, 2.0 * TILE + 4.0, 22.0, 20.0);
        let hit = run(&lv, &mut body, Vec2::new(300.0, 0.0), 90);
        assert!(!hit.right);
        assert!(
            body.left() > 7.0 * TILE,
            "crossed the platform: {}",
            body.left()
        );
    }

    #[test]
    fn falling_body_inside_one_way_row_drops_through() {
        // A body whose feet are already below the platform's top (it jumped
        // up into it and turned round) must not snap up onto it.
        let lv = level(ONE_WAY);
        let mut body = Aabb::new(3.0 * TILE + 10.0, 2.0 * TILE + 10.0 - 30.0, 22.0, 30.0);
        let mut vel = Vec2::new(0.0, 200.0);
        let hit = move_body(&lv, &mut body, &mut vel, TICK);
        assert!(!hit.down);
    }

    const TALL_DROP: &str = "\
P.....
......
......
......
......
......
......
......
......
......
..==..
......
######";

    #[test]
    fn no_tunnelling_at_terminal_velocity_onto_one_tile_floor() {
        // A one-tile-thick floor (and a zero-thickness one-way platform) must
        // stop a body falling at the terminal speed, and far faster.
        let lv = level(TALL_DROP);
        for speed in [MAX_FALL_SPEED, 4.0 * MAX_FALL_SPEED, 20.0 * MAX_FALL_SPEED] {
            let mut body = Aabb::new(2.0 * TILE + 5.0, 0.0, 22.0, 30.0);
            let mut landed = false;
            for _ in 0..600 {
                let mut vel = Vec2::new(0.0, speed);
                if move_body(&lv, &mut body, &mut vel, TICK).down {
                    landed = true;
                    break;
                }
            }
            assert!(landed, "landed at {speed} px/s");
            assert_eq!(body.bottom(), 10.0 * TILE, "on the one-way at {speed} px/s");
            // Off to the side of the platform: the ground (row 12) stops it.
            let mut body = Aabb::new(4.0 * TILE + 5.0, 0.0, 22.0, 30.0);
            for _ in 0..600 {
                let mut vel = Vec2::new(0.0, speed);
                if move_body(&lv, &mut body, &mut vel, TICK).down {
                    break;
                }
            }
            assert_eq!(body.bottom(), 12.0 * TILE, "on the ground at {speed} px/s");
        }
    }

    #[test]
    fn overlaps_is_strict() {
        let a = Aabb::new(0.0, 0.0, 10.0, 10.0);
        assert!(a.overlaps(&Aabb::new(5.0, 5.0, 10.0, 10.0)));
        assert!(
            !a.overlaps(&Aabb::new(10.0, 0.0, 10.0, 10.0)),
            "touching edges"
        );
        assert!(!a.overlaps(&Aabb::new(0.0, 10.0, 10.0, 10.0)));
    }
}
