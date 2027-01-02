//! Enemies: the walker, the hopper, the bat and the hedgehog.
//!
//! - **Walker** patrols at a slow, steady pace and turns round at walls, at
//!   spikes and at the edge of whatever it walks on. It falls if it is
//!   pushed off something.
//! - **Hopper** sits still until the player comes within range, crouches for
//!   [`HOPPER_CROUCH_TICKS`] (the telegraph: draw it squashing down, see
//!   [`Enemy::crouch_progress`]), then hops toward the player and lands with
//!   gravity. It rests a moment after every landing.
//!
//! - **Bat** flies back and forth up to [`BAT_RANGE`] from where it was placed,
//!   in waves; walls turn it back.
//! - **Hedgehog** patrols like a walker, slower; landing on it hurts. Jump over
//!   it, or send the cat.
//!
//! Every enemy sleeps ([`EnemyState::Dormant`]) until the player is within
//! [`ACTIVATION_RANGE`], so encounters play out the same however long the
//! player took to get there.

use super::habits::Hop;
use super::level::{Cell, Level, Tile, TILE};
use super::physics::{move_body, sin, tile_coord, Aabb, Facing, Vec2};
use super::temper::Temper;
use super::TICK;

pub const WALKER_W: f32 = 26.0;
pub const WALKER_H: f32 = 24.0;
pub const WALKER_SPEED: f32 = 60.0;

pub const HEDGEHOG_W: f32 = 28.0;
pub const HEDGEHOG_H: f32 = 22.0;
pub const HEDGEHOG_SPEED: f32 = 45.0;

pub const BAT_W: f32 = 26.0;
pub const BAT_H: f32 = 20.0;
pub const BAT_SPEED: f32 = 85.0;
/// How far a bat flies from its spawn before turning back.
pub const BAT_RANGE: f32 = 5.0 * TILE;
/// Half the height of its waves.
pub const BAT_WAVE: f32 = 26.0;
/// One wave, in steps (2 s).
pub const BAT_WAVE_TICKS: u32 = 240;

pub const HOPPER_W: f32 = 26.0;
pub const HOPPER_H: f32 = 26.0;
/// The hopper starts its telegraph when the player is this close, horizontally...
pub const HOPPER_RANGE_X: f32 = 7.0 * TILE;
/// ...and vertically.
pub const HOPPER_RANGE_Y: f32 = 5.0 * TILE;
/// Length of the crouch telegraph before a hop (0.45 s).
pub const HOPPER_CROUCH_TICKS: u32 = 54;
/// Rest after landing before the next telegraph may start (0.6 s).
pub const HOPPER_REST_TICKS: u32 = 72;
pub const HOPPER_HOP_SPEED: f32 = 640.0;
pub const HOPPER_HOP_VX: f32 = 130.0;
/// The hops of a hopper that learns: low and far, or high and short.
pub const HOPPER_LONG_SPEED: f32 = 540.0;
pub const HOPPER_LONG_VX: f32 = 220.0;
pub const HOPPER_HIGH_SPEED: f32 = 780.0;
pub const HOPPER_HIGH_VX: f32 = 60.0;

pub const ENEMY_GRAVITY: f32 = 2400.0;
pub const ENEMY_MAX_FALL: f32 = 900.0;
/// How long a stomped enemy stays on screen, flat and harmless (0.5 s).
pub const SQUASH_TICKS: u32 = 60;
/// Enemies wake when the player is this close horizontally.
pub const ACTIVATION_RANGE: f32 = 26.0 * TILE;

/// Which enemy it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnemyKind {
    Walker,
    Hopper,
    Bat,
    Hedgehog,
}

impl EnemyKind {
    /// Landing on it defeats it (otherwise it hurts).
    pub fn stompable(self) -> bool {
        self != EnemyKind::Hedgehog
    }

    /// Collision box size (width, height).
    pub fn size(self) -> (f32, f32) {
        match self {
            EnemyKind::Walker => (WALKER_W, WALKER_H),
            EnemyKind::Hopper => (HOPPER_W, HOPPER_H),
            EnemyKind::Bat => (BAT_W, BAT_H),
            EnemyKind::Hedgehog => (HEDGEHOG_W, HEDGEHOG_H),
        }
    }
}

/// What an enemy is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyState {
    /// Asleep until the player comes within [`ACTIVATION_RANGE`]. Does not move.
    Dormant,
    /// Walker or hedgehog patrolling (also while falling).
    Walking,
    /// Bat on the wing, `ticks` into its wave.
    Flying { ticks: u32 },
    /// Hopper on the ground; `ticks` left before it may start a telegraph.
    Resting { ticks: u32 },
    /// Hopper telegraphing; it leaves the ground when `ticks` reaches 0.
    Crouching { ticks: u32 },
    /// Hopper in the air.
    Hopping,
    /// Stomped flat and harmless; removed when `ticks` reaches 0.
    Squashed { ticks: u32 },
}

/// One enemy. Read it through the accessors.
#[derive(Clone, Debug, PartialEq)]
pub struct Enemy {
    id: u32,
    kind: EnemyKind,
    pub(crate) body: Aabb,
    pub(crate) vel: Vec2,
    pub(crate) facing: Facing,
    pub(crate) state: EnemyState,
    pub(crate) on_ground: bool,
    /// The box at the start of the last step (for stomps).
    pub(crate) prev_body: Aabb,
    /// Where it was placed (feet).
    home: Vec2,
    /// A hopper's next hop.
    pub(crate) hop: Hop,
    /// What sort of its kind it is, in a level whose opponents have one.
    pub(crate) temper: Option<Temper>,
    /// How fast it walks, as a share of its usual speed.
    pub(crate) pace: f32,
}

impl Enemy {
    /// An enemy standing on the bottom of `cell`, asleep, facing left (toward
    /// a player coming from the start of the level).
    pub fn spawn(id: u32, kind: EnemyKind, cell: Cell) -> Enemy {
        let (w, h) = kind.size();
        let body = Aabb::standing_on(cell.floor(), w, h);
        Enemy {
            id,
            kind,
            body,
            vel: Vec2::ZERO,
            facing: Facing::Left,
            state: EnemyState::Dormant,
            on_ground: true,
            prev_body: body,
            home: cell.floor(),
            hop: Hop::default(),
            temper: None,
            pace: 1.0,
        }
    }

    /// Stable for the enemy's whole life, and the same after a respawn
    /// resets the enemies (it is the spawn's index in the level).
    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn kind(&self) -> EnemyKind {
        self.kind
    }

    pub fn aabb(&self) -> Aabb {
        self.body
    }

    /// Top-left corner, in pixels.
    pub fn position(&self) -> Vec2 {
        Vec2::new(self.body.x, self.body.y)
    }

    /// Bottom-centre, in pixels: anchor sprites here.
    pub fn feet(&self) -> Vec2 {
        self.body.feet()
    }

    pub fn velocity(&self) -> Vec2 {
        self.vel
    }

    pub fn facing(&self) -> Facing {
        self.facing
    }

    pub fn state(&self) -> EnemyState {
        self.state
    }

    pub fn on_ground(&self) -> bool {
        self.on_ground
    }

    /// Can hurt the player, or be stomped: anything but squashed.
    pub fn is_harmful(&self) -> bool {
        !matches!(self.state, EnemyState::Squashed { .. })
    }

    pub(crate) fn with_temper(self, temper: Option<Temper>) -> Enemy {
        Enemy { temper, ..self }
    }

    /// Its sort, if it has one.
    pub fn temper(&self) -> Option<Temper> {
        self.temper
    }

    /// Where it was placed.
    pub(crate) fn home(&self) -> Vec2 {
        self.home
    }

    /// Turns a walker to `side` (-1 or 1), unless it could not take a step there.
    pub(crate) fn turn(&mut self, side: f32, level: &Level) {
        let was = self.facing;
        if side != 0.0 && side != was.sign() {
            self.facing = was.flipped();
            let ahead = self.body.center_x() + side * (self.body.w * 0.5 + 1.0);
            let feet_row = tile_coord(self.body.bottom() - 1.0);
            if !self.can_walk_ahead(level) || level.is_solid(tile_coord(ahead), feet_row) {
                self.facing = was;
            }
        }
    }

    /// A hopper's telegraph starts on this step: the time to choose its hop.
    pub(crate) fn is_choosing(&self) -> bool {
        self.state
            == EnemyState::Crouching {
                ticks: HOPPER_CROUCH_TICKS,
            }
    }

    /// The hop a hopper is crouching for, or in.
    pub fn hop(&self) -> Hop {
        self.hop
    }

    /// Coming down from a hop: whoever was going to answer it has.
    pub(crate) fn is_landing(&self) -> bool {
        self.state == EnemyState::Hopping && self.vel.y > 0.0
    }

    /// During a hopper's telegraph, how far through it is, 0 to 1 (1 = about
    /// to hop). `None` otherwise.
    pub fn crouch_progress(&self) -> Option<f32> {
        match self.state {
            EnemyState::Crouching { ticks } => {
                Some(1.0 - ticks as f32 / HOPPER_CROUCH_TICKS as f32)
            }
            _ => None,
        }
    }

    /// While squashed, how far through the squash it is, 0 to 1. `None`
    /// otherwise.
    pub fn squash_progress(&self) -> Option<f32> {
        match self.state {
            EnemyState::Squashed { ticks } => Some(1.0 - ticks as f32 / SQUASH_TICKS as f32),
            _ => None,
        }
    }

    /// The box at the start of the last step.
    pub(crate) fn prev_aabb(&self) -> Aabb {
        self.prev_body
    }

    pub(crate) fn squash(&mut self) {
        self.state = EnemyState::Squashed {
            ticks: SQUASH_TICKS,
        };
        self.vel = Vec2::ZERO;
    }

    /// One step of AI and physics. `target` is the player's centre. Returns
    /// false when the enemy is gone (squash over, or fell out of the level).
    pub(crate) fn update(&mut self, level: &Level, target: Vec2) -> bool {
        self.prev_body = self.body;
        match self.state {
            EnemyState::Dormant => {
                if (target.x - self.body.center_x()).abs() > ACTIVATION_RANGE {
                    return true;
                }
                self.state = match self.kind {
                    EnemyKind::Walker | EnemyKind::Hedgehog => EnemyState::Walking,
                    EnemyKind::Bat => EnemyState::Flying { ticks: 0 },
                    EnemyKind::Hopper => EnemyState::Resting { ticks: 0 },
                };
            }
            EnemyState::Squashed { ticks } => {
                if ticks <= 1 {
                    return false;
                }
                self.state = EnemyState::Squashed { ticks: ticks - 1 };
                return true;
            }
            _ => {}
        }
        match self.kind {
            EnemyKind::Walker => self.update_walker(level, WALKER_SPEED),
            EnemyKind::Hedgehog => self.update_walker(level, HEDGEHOG_SPEED),
            EnemyKind::Bat => self.update_bat(level),
            EnemyKind::Hopper => self.update_hopper(level, target),
        }
        self.body.top() <= level.height_px()
    }

    fn fall(&mut self) {
        self.vel.y = (self.vel.y + ENEMY_GRAVITY * TICK).min(ENEMY_MAX_FALL);
    }

    fn update_bat(&mut self, level: &Level) {
        let EnemyState::Flying { ticks } = self.state else {
            return;
        };
        let ticks = (ticks + 1) % BAT_WAVE_TICKS;
        self.state = EnemyState::Flying { ticks };
        let speed = BAT_SPEED * level.rules().enemy_speed;
        let phase = ticks as f32 / BAT_WAVE_TICKS as f32 * std::f32::consts::TAU;
        let y = self.home.y - self.body.h + sin(phase) * BAT_WAVE;
        self.vel = Vec2::new(self.facing.sign() * speed, 0.0);
        let hit = move_body(level, &mut self.body, &mut self.vel, TICK);
        // Up and down by hand: planks are floors to `move_body`, not to a bat.
        let wave = Aabb { y, ..self.body };
        let (rows, cols) = (wave.tile_rows(), wave.tile_cols());
        if !(rows.0..=rows.1).any(|ty| (cols.0..=cols.1).any(|tx| level.is_solid(tx, ty))) {
            self.vel.y = (y - self.body.y) / TICK;
            self.body = wave;
        }
        let out = (self.body.center_x() - self.home.x) * self.facing.sign() > BAT_RANGE;
        if hit.left || hit.right || out {
            self.facing = self.facing.flipped();
        }
    }

    fn update_walker(&mut self, level: &Level, speed: f32) {
        self.vel.x = self.facing.sign() * speed * self.pace * level.rules().enemy_speed;
        self.fall();
        let hit = move_body(level, &mut self.body, &mut self.vel, TICK);
        self.on_ground = hit.down;
        let blocked = match self.facing {
            Facing::Left => hit.left,
            Facing::Right => hit.right,
        };
        if blocked || (self.on_ground && !self.can_walk_ahead(level)) {
            self.facing = self.facing.flipped();
        }
    }

    /// Ground continues just past the leading edge, and no spikes there.
    fn can_walk_ahead(&self, level: &Level) -> bool {
        let probe_x = match self.facing {
            Facing::Left => self.body.left() - 1.0,
            Facing::Right => self.body.right() + 1.0,
        };
        let tx = tile_coord(probe_x);
        let feet_row = tile_coord(self.body.bottom() - 1.0);
        let below_row = tile_coord(self.body.bottom() + 1.0);
        level.supports(tx, below_row) && level.tile(tx, feet_row) != Tile::Spikes
    }

    fn update_hopper(&mut self, level: &Level, target: Vec2) {
        let dx = target.x - self.body.center_x();
        let dy = target.y - self.body.center_y();
        match self.state {
            EnemyState::Resting { ticks } => {
                self.vel.x = 0.0;
                if dx < -1.0 {
                    self.facing = Facing::Left;
                } else if dx > 1.0 {
                    self.facing = Facing::Right;
                }
                if ticks > 0 {
                    self.state = EnemyState::Resting { ticks: ticks - 1 };
                } else if self.on_ground && dx.abs() <= HOPPER_RANGE_X && dy.abs() <= HOPPER_RANGE_Y
                {
                    self.state = EnemyState::Crouching {
                        ticks: HOPPER_CROUCH_TICKS,
                    };
                }
            }
            EnemyState::Crouching { ticks } => {
                self.vel.x = 0.0;
                if ticks > 1 {
                    self.state = EnemyState::Crouching { ticks: ticks - 1 };
                } else {
                    self.state = EnemyState::Hopping;
                    let (along, up) = match self.hop {
                        Hop::Pounce => (HOPPER_HOP_VX, HOPPER_HOP_SPEED),
                        Hop::Long => (HOPPER_LONG_VX, HOPPER_LONG_SPEED),
                        Hop::High => (HOPPER_HIGH_VX, HOPPER_HIGH_SPEED),
                    };
                    self.vel = Vec2::new(self.facing.sign() * along, -up);
                    self.on_ground = false;
                }
            }
            _ => {}
        }
        self.fall();
        let hit = move_body(level, &mut self.body, &mut self.vel, TICK);
        self.on_ground = hit.down;
        if self.state == EnemyState::Hopping && hit.down {
            self.vel.x = 0.0;
            self.state = EnemyState::Resting {
                ticks: HOPPER_REST_TICKS,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(map: &str) -> Level {
        Level::parse(map).unwrap()
    }

    fn first_enemy(level: &Level) -> Enemy {
        let spawn = level.enemy_spawns()[0];
        Enemy::spawn(0, spawn.kind, spawn.cell)
    }

    /// Runs the enemy for `n` ticks with the player standing at `target`,
    /// recording the facing each tick.
    fn run(enemy: &mut Enemy, level: &Level, target: Vec2, n: usize) -> Vec<Facing> {
        (0..n)
            .map(|_| {
                assert!(enemy.update(level, target));
                enemy.facing()
            })
            .collect()
    }

    #[test]
    fn walker_turns_at_a_ledge() {
        // Platform columns 2..=7 over a pit.
        let lv = level(
            "\
P...........
....w.......
..######....
............",
        );
        let mut w = first_enemy(&lv);
        let target = Vec2::new(0.0, 0.0);
        let facings = run(&mut w, &lv, target, 2400);
        assert!(facings.contains(&Facing::Right) && facings.contains(&Facing::Left));
        // It never left the platform.
        assert!(w.on_ground());
        assert!(w.aabb().left() >= 2.0 * TILE - 1.0 && w.aabb().right() <= 8.0 * TILE + 1.0);
        // It went close to both edges.
        let mut w = first_enemy(&lv);
        let (mut min_x, mut max_x) = (f32::MAX, f32::MIN);
        for _ in 0..2400 {
            w.update(&lv, target);
            min_x = min_x.min(w.aabb().left());
            max_x = max_x.max(w.aabb().right());
        }
        assert!(min_x < 2.0 * TILE + 4.0, "reached the left edge: {min_x}");
        assert!(max_x > 8.0 * TILE - 4.0, "reached the right edge: {max_x}");
    }

    #[test]
    fn walker_turns_at_a_wall() {
        let lv = level(
            "\
P..........
..B..w...B.
###########",
        );
        let mut w = first_enemy(&lv);
        assert_eq!(w.facing(), Facing::Left);
        let target = Vec2::new(0.0, 0.0);
        let mut turned_at = None;
        for t in 0..600 {
            w.update(&lv, target);
            if w.facing() == Facing::Right {
                turned_at = Some(t);
                break;
            }
        }
        assert!(turned_at.is_some(), "turned round");
        assert_eq!(w.aabb().left(), 3.0 * TILE, "against the wall at column 2");
        // And back again at the far wall.
        let facings = run(&mut w, &lv, target, 600);
        assert!(facings.contains(&Facing::Left));
        assert!(w.aabb().right() <= 9.0 * TILE);
    }

    #[test]
    fn walker_turns_at_spikes() {
        let lv = level(
            "\
P..........
.^...w.....
###########",
        );
        let mut w = first_enemy(&lv);
        let target = Vec2::new(0.0, 0.0);
        let mut min_x = f32::MAX;
        for _ in 0..600 {
            w.update(&lv, target);
            min_x = min_x.min(w.aabb().left());
        }
        assert!(
            min_x >= 2.0 * TILE - 1.5,
            "never walked onto the spikes: {min_x}"
        );
    }

    #[test]
    fn enemies_sleep_until_the_player_is_near() {
        let lv = level(
            "\
P..........
.....w.....
###########",
        );
        let mut w = first_enemy(&lv);
        let far = Vec2::new(w.aabb().center_x() + ACTIVATION_RANGE + 50.0, 0.0);
        run(&mut w, &lv, far, 120);
        assert_eq!(w.state(), EnemyState::Dormant);
        assert_eq!(w.aabb(), first_enemy(&lv).aabb(), "did not move");
        let near = Vec2::new(w.aabb().center_x() + 100.0, 0.0);
        run(&mut w, &lv, near, 1);
        assert_eq!(w.state(), EnemyState::Walking);
    }

    const HOP_FIELD: &str = "\
P...................
....................
....................
....................
...........h........
####################";

    #[test]
    fn hopper_telegraphs_then_hops_toward_the_player() {
        let lv = level(HOP_FIELD);
        let mut h = first_enemy(&lv);
        let start = h.aabb();
        // Player 4 tiles to the left, on the same ground.
        let target = Vec2::new(start.center_x() - 4.0 * TILE, start.center_y());
        h.update(&lv, target); // wakes, rests 0 ticks
        h.update(&lv, target);
        assert!(
            matches!(h.state(), EnemyState::Crouching { .. }),
            "{:?}",
            h.state()
        );
        assert_eq!(h.facing(), Facing::Left);
        assert_eq!(h.crouch_progress().map(|p| p < 0.1), Some(true));
        // The whole telegraph keeps it on the spot.
        let mut ticks = 0;
        while matches!(h.state(), EnemyState::Crouching { .. }) {
            h.update(&lv, target);
            ticks += 1;
            assert!(ticks <= HOPPER_CROUCH_TICKS, "telegraph too long");
        }
        assert!(ticks >= HOPPER_CROUCH_TICKS - 1, "telegraph lasted {ticks}");
        assert_eq!(h.state(), EnemyState::Hopping);
        // In the air, moving toward the player, then back on the ground.
        let mut peak = 0.0_f32;
        for _ in 0..240 {
            h.update(&lv, target);
            peak = peak.max(start.bottom() - h.aabb().bottom());
            if h.state() != EnemyState::Hopping {
                break;
            }
        }
        assert!(matches!(h.state(), EnemyState::Resting { .. }));
        assert!(h.on_ground());
        assert!(peak > TILE, "a real hop: {peak}");
        assert!(
            h.aabb().center_x() < start.center_x() - TILE,
            "moved toward the player"
        );
        assert_eq!(h.aabb().bottom(), start.bottom(), "landed on the ground");
    }

    #[test]
    fn hopper_waits_while_the_player_is_out_of_range() {
        let lv = level(HOP_FIELD);
        let mut h = first_enemy(&lv);
        let start = h.aabb();
        let target = Vec2::new(start.center_x() + HOPPER_RANGE_X + 20.0, start.center_y());
        run(&mut h, &lv, target, 600);
        assert!(matches!(h.state(), EnemyState::Resting { .. }));
        assert_eq!(h.aabb(), start);
        assert_eq!(h.facing(), Facing::Right, "but it watches the player");
    }

    #[test]
    fn squashed_enemy_is_harmless_then_gone() {
        let lv = level(HOP_FIELD);
        let mut h = first_enemy(&lv);
        h.squash();
        assert!(!h.is_harmful());
        let target = Vec2::ZERO;
        for _ in 0..SQUASH_TICKS - 1 {
            assert!(h.update(&lv, target));
        }
        assert!(!h.update(&lv, target), "removed after the squash");
    }

    #[test]
    fn enemy_falling_out_of_the_level_is_gone() {
        let lv = level(
            "\
P....
..w..
.....
#...#",
        );
        let mut w = first_enemy(&lv);
        let target = Vec2::new(64.0, 0.0);
        let mut gone = false;
        for _ in 0..240 {
            if !w.update(&lv, target) {
                gone = true;
                break;
            }
        }
        assert!(gone);
    }

    #[test]
    fn bat_flies_its_beat_through_planks_and_turns_at_walls() {
        let level = level(
            "\
P.............
..............
#......b...===
..........====
..............
##############",
        );
        let mut bat = first_enemy(&level);
        let home = bat.position();
        let (mut low, mut high, mut left, mut right) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        let mut turns = 0;
        for _ in 0..1200 {
            let before = bat.facing();
            assert!(bat.update(&level, home));
            turns += u32::from(bat.facing() != before);
            let a = bat.aabb();
            (low, high) = (low.min(a.y), high.max(a.y));
            (left, right) = (left.min(a.x), right.max(a.right()));
        }
        assert!(high - low > BAT_WAVE, "it bobs: {}", high - low);
        assert!(left >= TILE, "never into the wall: {left}");
        assert!(right > 11.5 * TILE, "past the first plank: {right}");
        assert!(turns >= 2);
    }

    #[test]
    fn only_the_hedgehog_cannot_be_stomped() {
        for kind in [EnemyKind::Walker, EnemyKind::Hopper, EnemyKind::Bat] {
            assert!(kind.stompable(), "{kind:?}");
        }
        assert!(!EnemyKind::Hedgehog.stompable());
    }

    #[test]
    fn the_level_sets_how_fast_enemies_walk() {
        let distance = |enemy_speed: f32| {
            let level = level("w........P\n##########").with_rules(crate::game::Rules {
                enemy_speed,
                ..Default::default()
            });
            let mut walker = first_enemy(&level);
            walker.facing = Facing::Right;
            let from = walker.position().x;
            for _ in 0..120 {
                walker.update(&level, from_start());
            }
            (walker.position().x - from).abs()
        };
        let (slow, fast) = (distance(1.0), distance(1.5));
        assert!((fast / slow - 1.5).abs() < 0.05, "{slow} then {fast}");
    }

    fn from_start() -> Vec2 {
        Vec2::new(0.0, 0.0)
    }
}
