//! The bosses: one per world, at the end of its third level.
//!
//! All three share one cycle, so a player who has read one can read the next:
//! **roam** toward the player, **wind up** (the telegraph), **attack**, then
//! lie **dazed** for a while. Each takes [`BOSS_HP`] stomps, gets a little
//! faster with every one, and cannot be hit, nor hurt the player, for
//! [`BOSS_INVULN_TICKS`] after one.
//!
//! - **Beetle king**: charges until the edge of its arena stops it. Can be
//!   stomped at any time.
//! - **Bat queen**: hovers out of reach, swoops at where the player stood, and
//!   rests where it lands. Can be stomped whenever it can be reached.
//! - **Hedgehog king**: rolls across the arena and back, ends up on its back,
//!   and can be stomped only then.
//!
//! The arena is the level floor around the spawn, up to the first wall or edge
//! on each side. A boss sleeps until the player steps into it and never leaves.

use super::habits::Plan;
use super::level::{BossSpawn, Cell, Level, Tile, TILE};
use super::physics::{Aabb, Facing, Vec2};
use super::TICK;

/// Stomps a boss takes.
pub const BOSS_HP: u32 = 3;
/// After a stomp: it cannot be hit, nor hurt the player (1 s).
pub const BOSS_INVULN_TICKS: u32 = 120;
/// How much faster each stomp makes it.
const RAGE: f32 = 0.18;
/// How far from its spawn the arena may reach, in tiles. Anything the player
/// can stand on past it is safe ground, so keep arenas inside it.
pub const ARENA_REACH: i32 = 16;
/// The defeat sequence (1 s).
pub const DEFEAT_TICKS: u32 = 120;
/// The telegraph before an attack (0.45 s).
pub const WINDUP_TICKS: u32 = 54;
/// What holding an attack back adds to it (0.35 s).
pub const HOLD_TICKS: u32 = 42;
/// How far a feint rushes, px.
pub const FEINT_REACH: f32 = 3.0 * TILE;
/// Height the bat queen hovers at, above the floor.
const HOVER: f32 = 4.4 * TILE;
const HOVER_WAVE: f32 = 12.0;
/// How fast the bat queen climbs back.
const RISE_SPEED: f32 = 190.0;
/// How much smaller the box that hurts is than the one that can be stomped.
const MERCY: f32 = 6.0;

/// Which boss it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BossKind {
    Beetle,
    Bat,
    Hedgehog,
}

impl BossKind {
    /// Collision box size (width, height).
    pub fn size(self) -> (f32, f32) {
        match self {
            BossKind::Beetle => (60.0, 46.0),
            BossKind::Bat => (60.0, 38.0),
            BossKind::Hedgehog => (56.0, 44.0),
        }
    }

    fn roam_speed(self) -> f32 {
        match self {
            BossKind::Beetle => 75.0,
            BossKind::Bat => 120.0,
            BossKind::Hedgehog => 60.0,
        }
    }

    fn attack_speed(self) -> f32 {
        match self {
            BossKind::Beetle => 340.0,
            BossKind::Bat => 430.0,
            BossKind::Hedgehog => 360.0,
        }
    }

    fn roam_ticks(self) -> u32 {
        match self {
            BossKind::Beetle => 150,
            BossKind::Bat => 170,
            BossKind::Hedgehog => 130,
        }
    }

    fn dazed_ticks(self) -> u32 {
        match self {
            BossKind::Beetle => 130,
            BossKind::Bat => 130,
            BossKind::Hedgehog => 190,
        }
    }
}

/// What a boss is doing. `ticks` are steps left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BossState {
    /// Until the player steps into the arena.
    Asleep,
    Roaming {
        ticks: u32,
    },
    WindingUp {
        ticks: u32,
    },
    /// `to` is where the bat queen swoops; `bounces` are the turns the
    /// hedgehog king has left.
    Attacking {
        to: Vec2,
        bounces: u32,
    },
    Dazed {
        ticks: u32,
    },
    /// Beaten, and harmless. It is gone when `ticks` reaches 0.
    Defeated {
        ticks: u32,
    },
}

/// The boss of a level. Read it through the accessors.
#[derive(Clone, Debug, PartialEq)]
pub struct Boss {
    kind: BossKind,
    body: Aabb,
    prev_body: Aabb,
    facing: Facing,
    state: BossState,
    hp: u32,
    invuln: u32,
    /// The arena's left and right limits, in pixels.
    arena: (f32, f32),
    /// The arena's floor, in pixels.
    floor: f32,
    /// Steps since it woke, for the hover's wave.
    age: u32,
    /// What it does with this attack.
    plan: Plan,
    /// Where the attack left from, px.
    rush_from: f32,
}

impl Boss {
    pub fn spawn(spawn: BossSpawn, level: &Level) -> Boss {
        let (w, h) = spawn.kind.size();
        let (x, y) = (spawn.cell.x, spawn.cell.y);
        let open = |tx: i32| {
            // A floor that can break or open is no floor to fight on.
            level.supports(tx, y + 1)
                && !matches!(level.tile(tx, y + 1), Tile::Cracked | Tile::Gate)
                && !level.is_solid(tx, y)
                && !level.is_solid(tx, y - 1)
                // Nor one that may become anything.
                && !(y - 1..=y + 1).any(|ty| level.in_zone(Cell::new(tx, ty)))
        };
        let reach = |dir: i32| {
            (1..=ARENA_REACH)
                .take_while(|i| open(x + i * dir))
                .last()
                .unwrap_or(0)
        };
        let feet = spawn.cell.floor();
        let body = Aabb::standing_on(feet, w, h);
        Boss {
            kind: spawn.kind,
            body,
            prev_body: body,
            facing: Facing::Left,
            state: BossState::Asleep,
            hp: BOSS_HP,
            invuln: 0,
            arena: (
                (x - reach(-1)) as f32 * TILE,
                (x + reach(1) + 1) as f32 * TILE,
            ),
            floor: feet.y,
            age: 0,
            plan: Plan::default(),
            rush_from: 0.0,
        }
    }

    /// What it does with this attack. Nothing shows it: that is the point of a feint.
    pub fn plan(&self) -> Plan {
        self.plan
    }

    #[cfg(test)]
    pub(crate) fn state_for_test(&mut self, state: BossState) {
        self.state = state;
    }

    /// What somebody who cannot know its plan would expect from what it shows.
    #[cfg(test)]
    pub(crate) fn as_it_looks(&mut self) {
        if let BossState::WindingUp { ticks } = self.state {
            // Held back, it looks ready to go at any moment.
            let gone = (WINDUP_TICKS + self.held() - ticks).min(WINDUP_TICKS - 1);
            self.state = BossState::WindingUp {
                ticks: WINDUP_TICKS - gone,
            };
        }
        self.plan = Plan::Charge;
    }

    /// An attack starts on this step: the time to choose what to do with it.
    pub(crate) fn is_choosing(&self, before: BossState) -> bool {
        self.kind == BossKind::Beetle
            && matches!(before, BossState::Roaming { .. })
            && matches!(self.state, BossState::WindingUp { .. })
    }

    /// What its plan adds to the wind-up.
    fn held(&self) -> u32 {
        match self.plan {
            Plan::Hold => HOLD_TICKS,
            Plan::Charge | Plan::Feint => 0,
        }
    }

    /// On this step its wind-up is complete, whether or not it goes now.
    pub(crate) fn is_ready(&self) -> bool {
        self.state
            == BossState::WindingUp {
                ticks: 1 + self.held(),
            }
    }

    /// Goes about this attack by `plan`.
    pub(crate) fn set_plan(&mut self, plan: Plan) {
        self.plan = plan;
        if plan == Plan::Hold {
            self.state = BossState::WindingUp {
                ticks: WINDUP_TICKS + HOLD_TICKS,
            };
        }
    }

    pub fn kind(&self) -> BossKind {
        self.kind
    }

    pub fn aabb(&self) -> Aabb {
        self.body
    }

    /// Bottom-centre, in pixels: anchor sprites here.
    pub fn feet(&self) -> Vec2 {
        self.body.feet()
    }

    pub fn facing(&self) -> Facing {
        self.facing
    }

    pub fn state(&self) -> BossState {
        self.state
    }

    /// Stomps left before it is beaten.
    pub fn hp(&self) -> u32 {
        self.hp
    }

    /// Just hit: blink it.
    pub fn is_invulnerable(&self) -> bool {
        self.invuln > 0
    }

    pub fn is_defeated(&self) -> bool {
        matches!(self.state, BossState::Defeated { .. })
    }

    /// Awake and not beaten: the fight is on.
    pub fn is_fighting(&self) -> bool {
        self.state != BossState::Asleep && !self.is_defeated()
    }

    /// The arena's left and right limits, in pixels.
    pub fn arena(&self) -> (f32, f32) {
        self.arena
    }

    /// How far through the telegraph, 0 to 1; `None` outside it. One that is held back
    /// stays at 1: it looks ready, and waits.
    pub fn windup_progress(&self) -> Option<f32> {
        match self.state {
            BossState::WindingUp { ticks } => {
                let gone = (WINDUP_TICKS + self.held()).saturating_sub(ticks);
                Some((gone as f32 / WINDUP_TICKS as f32).min(1.0))
            }
            _ => None,
        }
    }

    /// Landing on it now counts.
    pub fn can_be_stomped(&self) -> bool {
        self.invuln == 0
            && self.is_fighting()
            && (self.kind != BossKind::Hedgehog || matches!(self.state, BossState::Dazed { .. }))
    }

    /// The box that hurts the player, if it can now.
    pub(crate) fn harm_box(&self) -> Option<Aabb> {
        (self.invuln == 0 && !self.is_defeated()).then(|| {
            Aabb::new(
                self.body.x + MERCY,
                self.body.y + MERCY,
                self.body.w - 2.0 * MERCY,
                self.body.h - MERCY,
            )
        })
    }

    pub(crate) fn prev_aabb(&self) -> Aabb {
        self.prev_body
    }

    /// A stomp landed. Returns true when it was the last one it could take.
    pub(crate) fn hit(&mut self) -> bool {
        self.hp = self.hp.saturating_sub(1);
        self.invuln = BOSS_INVULN_TICKS;
        if self.hp == 0 {
            self.state = BossState::Defeated {
                ticks: DEFEAT_TICKS,
            };
            return true;
        }
        self.state = BossState::Roaming {
            ticks: self.kind.roam_ticks() / 2,
        };
        false
    }

    fn rage(&self) -> f32 {
        1.0 + RAGE * (BOSS_HP - self.hp) as f32
    }

    /// One step. `target` is the player's centre. Returns true on the step it
    /// wakes.
    pub(crate) fn update(&mut self, target: Vec2) -> bool {
        self.prev_body = self.body;
        self.invuln = self.invuln.saturating_sub(1);
        self.age = self.age.wrapping_add(1);
        match self.state {
            BossState::Asleep => {
                let (left, right) = self.arena;
                let inside = target.x > left + TILE && target.x < right;
                // High above the arena does not count as in it.
                if inside && (self.floor - target.y).abs() < 7.0 * TILE {
                    self.state = BossState::Roaming {
                        ticks: self.kind.roam_ticks(),
                    };
                    self.age = 0;
                    return true;
                }
            }
            BossState::Roaming { ticks } => {
                self.face(target.x);
                let gap = (target.x - self.body.center_x()).abs();
                if gap > 4.0 {
                    self.glide(self.kind.roam_speed() * self.rage());
                }
                let settled = self.hover();
                self.state = if ticks > 1 {
                    BossState::Roaming { ticks: ticks - 1 }
                } else if settled {
                    BossState::WindingUp {
                        ticks: WINDUP_TICKS,
                    }
                } else {
                    BossState::Roaming { ticks: 1 }
                };
            }
            BossState::WindingUp { ticks } => {
                self.face(target.x);
                self.state = if ticks > 1 {
                    BossState::WindingUp { ticks: ticks - 1 }
                } else {
                    let half = self.body.w * 0.5;
                    self.rush_from = self.body.center_x();
                    BossState::Attacking {
                        to: Vec2::new(
                            target.x.clamp(self.arena.0 + half, self.arena.1 - half),
                            self.floor,
                        ),
                        bounces: u32::from(self.kind == BossKind::Hedgehog),
                    }
                };
            }
            BossState::Attacking { to, bounces } => self.attack(to, bounces),
            BossState::Dazed { ticks } => {
                self.state = if ticks > 1 {
                    BossState::Dazed { ticks: ticks - 1 }
                } else {
                    BossState::Roaming {
                        ticks: self.kind.roam_ticks(),
                    }
                };
            }
            BossState::Defeated { ticks } => {
                self.state = BossState::Defeated {
                    ticks: ticks.saturating_sub(1),
                };
            }
        }
        false
    }

    fn attack(&mut self, to: Vec2, bounces: u32) {
        let speed = self.kind.attack_speed() * self.rage();
        let dazed = BossState::Dazed {
            ticks: self.kind.dazed_ticks(),
        };
        if self.kind == BossKind::Bat {
            let feet = self.feet();
            let (dx, dy) = (to.x - feet.x, to.y - feet.y);
            let left = (dx * dx + dy * dy).sqrt();
            let step = speed * TICK;
            if left <= step {
                self.body = Aabb::standing_on(to, self.body.w, self.body.h);
                self.state = dazed;
            } else {
                self.body.x += dx / left * step;
                self.body.y += dy / left * step;
            }
            return;
        }
        let at_the_end = self.glide(speed);
        let gone = self.body.center_x() - self.rush_from;
        if self.plan == Plan::Feint && gone.abs() >= FEINT_REACH {
            // It stops short, and means the next one. Too near the wall for that, it was a
            // charge, and pays for it.
            self.plan = Plan::Charge;
            self.state = BossState::WindingUp {
                ticks: WINDUP_TICKS,
            };
            return;
        }
        if at_the_end {
            if bounces > 0 {
                self.facing = self.facing.flipped();
                self.state = BossState::Attacking {
                    to,
                    bounces: bounces - 1,
                };
            } else {
                self.state = dazed;
            }
        }
    }

    fn face(&mut self, x: f32) {
        self.facing = if x < self.body.center_x() {
            Facing::Left
        } else {
            Facing::Right
        };
    }

    /// Moves the way it faces, within the arena. Returns true at its limit.
    fn glide(&mut self, speed: f32) -> bool {
        let x = self.body.x + self.facing.sign() * speed * TICK;
        let (low, high) = (self.arena.0, self.arena.1 - self.body.w);
        self.body.x = x.min(high).max(low);
        x <= low || x >= high
    }

    /// The bat queen climbs to its height and bobs there. Returns true once
    /// there (at once for the others, who stay on the floor).
    fn hover(&mut self) -> bool {
        if self.kind != BossKind::Bat {
            return true;
        }
        let wave = (self.age as f32 * TICK * 4.0).sin() * HOVER_WAVE;
        let wanted = self.floor - HOVER - self.body.h + wave;
        let gap = wanted - self.body.y;
        let step = RISE_SPEED * self.rage() * TICK;
        self.body.y += gap.clamp(-step, step);
        gap.abs() <= step
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::GameEvent;
    use crate::game::{Input, World, WorldStatus};

    fn arena(boss: char) -> Level {
        let map = format!(
            "{}\n{}\n{}\n{}\n{}\n{}\nP...#........{boss}.......#..G\n{}",
            ".".repeat(25),
            ".".repeat(25),
            ".".repeat(25),
            ".".repeat(25),
            ".".repeat(25),
            ".".repeat(25),
            "#".repeat(25)
        );
        Level::parse(&map).unwrap()
    }

    fn boss(ch: char) -> Boss {
        let level = arena(ch);
        Boss::spawn(level.boss_spawn().unwrap(), &level)
    }

    const INSIDE: Vec2 = Vec2 {
        x: 8.0 * TILE,
        y: 6.5 * TILE,
    };

    #[test]
    fn it_sleeps_until_the_player_is_in_its_arena() {
        let mut boss = boss('K');
        assert_eq!(boss.arena(), (5.0 * TILE, 21.0 * TILE));
        for _ in 0..300 {
            assert!(!boss.update(Vec2::new(2.0 * TILE, INSIDE.y)));
        }
        assert_eq!(boss.state(), BossState::Asleep);
        assert!(boss.update(INSIDE), "wakes once");
        assert!(!boss.update(INSIDE));
        assert!(boss.is_fighting());
    }

    #[test]
    fn a_cracked_floor_ends_the_arena() {
        let map = "............\n............\n.P...K......\n########XX##";
        let level = Level::parse(map).unwrap();
        let boss = Boss::spawn(level.boss_spawn().unwrap(), &level);
        assert_eq!(boss.arena(), (0.0, 8.0 * TILE));
    }

    #[test]
    fn every_boss_goes_round_its_cycle_inside_the_arena() {
        for ch in ['K', 'V', 'Z'] {
            let mut boss = boss(ch);
            let (mut wound_up, mut attacked, mut dazed, mut back) = (false, false, false, false);
            for _ in 0..1500 {
                boss.update(INSIDE);
                match boss.state() {
                    BossState::WindingUp { .. } => wound_up = true,
                    BossState::Attacking { .. } => attacked |= wound_up,
                    BossState::Dazed { .. } => dazed |= attacked,
                    BossState::Roaming { .. } => back |= dazed,
                    _ => {}
                }
                let (a, (left, right)) = (boss.aabb(), boss.arena());
                assert!(a.left() >= left - 0.1 && a.right() <= right + 0.1, "{ch}");
                assert!(a.bottom() <= boss.floor + 0.1, "{ch}");
            }
            assert!(back, "{ch}: {wound_up} {attacked} {dazed}");
        }
    }

    #[test]
    fn the_hedgehog_king_is_only_open_while_dazed() {
        let mut boss = boss('Z');
        let mut open = 0;
        for _ in 0..1500 {
            boss.update(INSIDE);
            let dazed = matches!(boss.state(), BossState::Dazed { .. });
            assert_eq!(boss.can_be_stomped(), dazed);
            open += u32::from(dazed);
        }
        assert!(open > 120, "there is time to take it: {open}");
    }

    #[test]
    fn three_hits_beat_it_and_each_buys_a_second() {
        let mut boss = boss('K');
        boss.update(INSIDE);
        for left in [2, 1] {
            assert!(boss.can_be_stomped());
            assert!(!boss.hit());
            assert_eq!(boss.hp(), left);
            for _ in 0..BOSS_INVULN_TICKS - 1 {
                boss.update(INSIDE);
                assert!(!boss.can_be_stomped() && boss.harm_box().is_none());
            }
            boss.update(INSIDE);
        }
        assert!(boss.hit());
        assert!(boss.is_defeated() && boss.harm_box().is_none());
    }

    #[test]
    fn the_goal_stays_shut_until_the_boss_is_beaten() {
        let map = "\
.......
.......
.......
P.G....
#######
.......
.......
.....K.
#######";
        let mut world = World::new(Level::parse(map).unwrap());
        let mut events: Vec<GameEvent> = Vec::new();
        let right = Input {
            right: true,
            ..Input::default()
        };
        for _ in 0..60 {
            world.step(&right, &mut events);
        }
        assert_eq!(world.status(), WorldStatus::Playing, "walked past it");
        assert!(!world.goal_is_open());
        world.boss = None;
        let left = Input {
            left: true,
            ..Input::default()
        };
        for _ in 0..60 {
            world.step(&left, &mut events);
        }
        assert_eq!(world.status(), WorldStatus::Complete);
    }
}
