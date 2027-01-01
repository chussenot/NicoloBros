//! Lola's black cat. It follows her, and on command pounces on an enemy or
//! fetches coins. The design, with the reasons, is in `docs/characters.md`.
//!
//! Following replays Lola's own path a few steps late, so the cat runs and
//! jumps exactly where she did and never needs to find a way. On an errand it
//! leaps in straight lines (with a cosmetic arc) along paths checked to be
//! clear of solid tiles.

use std::collections::VecDeque;

use super::enemy::Enemy;
use super::level::Level;
use super::physics::{tile_coord, Aabb, Facing, Vec2};
use super::player::{Player, PLAYER_W};
use super::world::Coin;
use super::TICK;
use crate::events::GameEvent;

/// The cat's box, in pixels.
pub const CAT_W: f32 = 20.0;
pub const CAT_H: f32 = 16.0;
/// How far from Lola's centre an errand may reach, px (7 tiles).
pub const CAT_REACH: f32 = 224.0;
/// The most coins one errand brings back.
pub const CAT_MAX_COINS: u32 = 5;
/// Ticks after the cat is back before it can go again (1.5 s).
pub const CAT_COOLDOWN_TICKS: u32 = 180;
/// Speed on an errand, px/s. Faster than Lola's dash, so it catches up.
pub const CAT_SPEED: f32 = 560.0;
/// How many of Lola's moving steps the cat stays behind her.
pub const FOLLOW_STEPS: usize = 22;
/// Resting closer to Lola than this, the cat makes room, px.
pub const REST_GAP: f32 = 24.0;
/// The longest way back before the cat gives up and reappears by Lola (2 s).
pub const RETURN_TICKS: u32 = 240;

/// Speed of making room, px/s.
const SIDESTEP_SPEED: f32 = 120.0;
/// How fast the cat closes in on Lola's path in the air, px per step.
const CLOSE_IN: f32 = 2.0;
/// Height of a leap's arc, as a share of its length, and its cap in px.
const ARC_RATIO: f32 = 0.2;
const ARC_MAX: f32 = 36.0;
/// Half the side of the box that must fit along an errand's path.
const PROBE: f32 = 5.0;

/// What the cat looks like it is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FamiliarAnim {
    Sit,
    Run,
    /// In the air: following a jump, pouncing or bounding.
    Leap,
}

/// One remembered position of Lola's feet.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    feet: Vec2,
    grounded: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Errand {
    /// At Lola's heels.
    Follow,
    /// Going for the enemy with this id.
    Pounce { enemy: u32 },
    /// Going for the coin at this index, with `left` more allowed after it.
    Fetch { coin: usize, left: u32 },
    /// Coming back; `ticks` left before it gives up.
    Return { ticks: u32 },
}

/// A straight move in progress, drawn as an arc.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Leap {
    /// Where the cat is on the straight line (its centre).
    at: Vec2,
    travelled: f32,
    lift: f32,
}

impl Leap {
    fn new(from: Vec2, to: Vec2) -> Leap {
        Leap {
            at: from,
            travelled: 0.0,
            lift: (distance(from, to) * ARC_RATIO).min(ARC_MAX),
        }
    }

    /// One step toward `to`, which may move. Returns true on arrival.
    fn advance(&mut self, to: Vec2) -> bool {
        let left = distance(self.at, to);
        let step = CAT_SPEED * TICK;
        if left <= step {
            self.at = to;
            return true;
        }
        self.at.x += (to.x - self.at.x) * step / left;
        self.at.y += (to.y - self.at.y) * step / left;
        self.travelled += step;
        false
    }

    /// The centre to show: on the arc where it fits, else on the line.
    fn shown(&self, level: &Level, to: Vec2) -> Vec2 {
        let total = self.travelled + distance(self.at, to);
        if total <= 0.0 {
            return self.at;
        }
        let p = self.travelled / total;
        let arc = Vec2::new(self.at.x, self.at.y - self.lift * 4.0 * p * (1.0 - p));
        if fits(level, arc) {
            arc
        } else {
            self.at
        }
    }
}

/// What the cat did this step, for the world to apply.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Deed {
    /// The id of the enemy it struck.
    pub strike: Option<u32>,
    /// The index of the coin it took.
    pub coin: Option<usize>,
}

/// The cat. Read it through the accessors; the world moves it.
#[derive(Clone, Debug, PartialEq)]
pub struct Familiar {
    feet: Vec2,
    facing: Facing,
    anim: FamiliarAnim,
    errand: Errand,
    leap: Option<Leap>,
    cooldown: u32,
    /// Vanished until Lola is back (see [`Familiar::mourn`]).
    gone: bool,
    /// The point of Lola's path the cat is at, and the ones after it.
    here: Step,
    trail: VecDeque<Step>,
    /// How far beside `here` the cat rests, px. Walks off as it follows.
    offset: f32,
}

impl Familiar {
    /// A cat resting beside `player`.
    pub(crate) fn beside(player: &Player, level: &Level) -> Familiar {
        let here = Step {
            feet: player.feet(),
            grounded: true,
        };
        let mut cat = Familiar {
            feet: here.feet,
            facing: player.facing(),
            anim: FamiliarAnim::Sit,
            errand: Errand::Follow,
            leap: None,
            cooldown: 0,
            gone: false,
            here,
            trail: VecDeque::new(),
            offset: 0.0,
        };
        while cat.make_room(level, player) {}
        cat.anim = FamiliarAnim::Sit;
        cat.facing = player.facing();
        cat
    }

    /// Bottom-centre, in pixels: anchor sprites here.
    pub fn feet(&self) -> Vec2 {
        self.feet
    }

    pub fn center(&self) -> Vec2 {
        Vec2::new(self.feet.x, self.feet.y - CAT_H * 0.5)
    }

    pub fn aabb(&self) -> Aabb {
        Aabb::standing_on(self.feet, CAT_W, CAT_H)
    }

    pub fn facing(&self) -> Facing {
        self.facing
    }

    pub fn anim(&self) -> FamiliarAnim {
        self.anim
    }

    /// A command would be obeyed now (its eyes glow).
    pub fn is_ready(&self) -> bool {
        self.errand == Errand::Follow && self.cooldown == 0
    }

    /// Vanished for the moment: do not draw it.
    pub fn is_gone(&self) -> bool {
        self.gone
    }

    /// Flying at an enemy.
    pub fn is_pouncing(&self) -> bool {
        matches!(self.errand, Errand::Pounce { .. })
    }

    /// Lola lost a life, and the world holds still: a cat on the ground sits
    /// down, one in the air vanishes rather than hang there.
    pub(crate) fn mourn(&mut self, events: &mut Vec<GameEvent>) {
        if self.anim == FamiliarAnim::Leap {
            self.puff(events);
            self.gone = true;
        } else {
            self.anim = FamiliarAnim::Sit;
        }
        self.errand = Errand::Follow;
        self.leap = None;
    }

    /// The goal is reached, and the world holds still for good: a cat in the
    /// air joins Lola, or vanishes if she is in the air too.
    pub(crate) fn celebrate(
        &mut self,
        level: &Level,
        player: &Player,
        events: &mut Vec<GameEvent>,
    ) {
        let leaping = self.anim == FamiliarAnim::Leap;
        self.mourn(events);
        if leaping && player.on_ground() {
            *self = Familiar::beside(player, level);
            self.puff(events);
        }
    }

    /// A command now would be for an enemy.
    pub(crate) fn sees_enemy(&self, level: &Level, player: &Player, enemies: &[Enemy]) -> bool {
        self.prey(level, player, enemies).is_some()
    }

    /// The enemy to go for and where to start from: the cat's own place, or
    /// Lola's if only she has a clear line.
    fn prey(&self, level: &Level, player: &Player, enemies: &[Enemy]) -> Option<(Vec2, u32)> {
        [self.center(), player.center()]
            .into_iter()
            .find_map(|from| Some((from, nearest_enemy(level, player, enemies, from)?)))
    }

    /// One step, after the player and the enemies have moved.
    pub(crate) fn update(
        &mut self,
        level: &Level,
        player: &Player,
        enemies: &[Enemy],
        coins: &[Coin],
        called: bool,
        events: &mut Vec<GameEvent>,
    ) -> Deed {
        self.remember(player);
        if called && self.is_ready() {
            self.send(level, player, enemies, coins, events);
        }
        match self.errand {
            Errand::Follow => {
                self.cooldown = self.cooldown.saturating_sub(1);
                self.follow(level, player);
                Deed::default()
            }
            Errand::Pounce { enemy } => {
                let prey = enemies.iter().find(|e| e.id() == enemy && e.is_harmful());
                let Some(prey) = prey.map(|e| e.aabb()) else {
                    self.head_back();
                    return Deed::default();
                };
                match self.leap_to(level, prey.center()) {
                    Progress::Going if !self.aabb().overlaps(&prey) => Deed::default(),
                    Progress::Blocked => {
                        self.head_back();
                        Deed::default()
                    }
                    _ => {
                        self.head_back();
                        Deed {
                            strike: Some(enemy),
                            coin: None,
                        }
                    }
                }
            }
            Errand::Fetch { coin, left } => {
                let target = coins[coin].center();
                let progress = if coins[coin].collected() {
                    Progress::Blocked
                } else {
                    self.leap_to(level, target)
                };
                let deed = match progress {
                    Progress::Going => return Deed::default(),
                    Progress::Arrived => Deed {
                        strike: None,
                        coin: Some(coin),
                    },
                    Progress::Blocked => Deed::default(),
                };
                let next = (left > 0)
                    .then(|| self.nearest_coin(level, player, coins, self.center(), Some(coin)))
                    .flatten();
                match next {
                    Some(next) => {
                        self.errand = Errand::Fetch {
                            coin: next,
                            left: left - 1,
                        };
                        self.leap = None;
                    }
                    None => self.head_back(),
                }
                deed
            }
            Errand::Return { ticks } => {
                let home = centre_of(self.here.feet);
                match self.leap_to(level, home) {
                    Progress::Going if ticks > 0 => {
                        self.errand = Errand::Return { ticks: ticks - 1 };
                    }
                    Progress::Arrived => self.settle(),
                    _ => {
                        self.puff(events);
                        self.feet = self.here.feet;
                        self.puff(events);
                        self.settle();
                    }
                }
                Deed::default()
            }
        }
    }

    /// Adds Lola's position to the trail when she has moved. Away on an
    /// errand, the cat's place on the trail keeps up with her.
    fn remember(&mut self, player: &Player) {
        let now = Step {
            feet: player.feet(),
            grounded: player.on_ground(),
        };
        if self.trail.back().unwrap_or(&self.here).feet != now.feet {
            self.trail.push_back(now);
        }
        if self.errand != Errand::Follow {
            self.offset = 0.0;
            while self.trail.len() > FOLLOW_STEPS {
                self.next_step();
            }
        }
    }

    /// Moves one step along the trail. Returns false at its end.
    fn next_step(&mut self) -> bool {
        match self.trail.pop_front() {
            Some(step) => {
                self.here = step;
                true
            }
            None => false,
        }
    }

    fn follow(&mut self, level: &Level, player: &Player) {
        let from = self.here.feet;
        // A platform carries Lola on, and the floor the cat would rest on away
        // from under it: it joins her there.
        let riding = player.is_riding();
        if riding && self.here.grounded && self.trail.len() > 1 {
            self.next_step();
        }
        // Never stop in mid-air: a jump is followed to its landing, and a step
        // off a ledge to where there is floor again.
        let due = riding && !self.trail.is_empty()
            || self.trail.len() > FOLLOW_STEPS
            || !self.here.grounded
            || !has_floor(level, self.feet);
        if due && self.next_step() {
            let dx = self.here.feet.x - from.x;
            let closing = self.offset.abs().min(dx.abs() * 0.5);
            self.offset -= closing * self.offset.signum();
            self.fit_offset(level);
            let joined = riding && self.trail.is_empty();
            if joined {
                self.facing = player.facing();
            } else if dx != 0.0 {
                self.facing = if dx < 0.0 {
                    Facing::Left
                } else {
                    Facing::Right
                };
            }
            self.anim = if joined && player.velocity().x.abs() < 5.0 {
                FamiliarAnim::Sit
            } else if self.here.grounded {
                FamiliarAnim::Run
            } else {
                FamiliarAnim::Leap
            };
            self.feet = Vec2::new(self.here.feet.x + self.offset, self.here.feet.y);
        } else if !(player.on_ground() && self.here.grounded && self.make_room(level, player)) {
            self.anim = if self.here.grounded {
                FamiliarAnim::Sit
            } else {
                FamiliarAnim::Leap
            };
        }
    }

    /// The cat is beside Lola's path, not on it, so there may be a wall there,
    /// or no floor where she landed: then it closes in on the path.
    fn fit_offset(&mut self, level: &Level) {
        let beside = |step: &Step| Vec2::new(step.feet.x + self.offset, step.feet.y);
        if in_solid(level, beside(&self.here)) {
            self.offset = 0.0;
            return;
        }
        let landing = std::iter::once(&self.here)
            .chain(&self.trail)
            .find(|step| step.grounded);
        if landing.is_some_and(|step| !has_floor(level, beside(step))) {
            self.offset = if self.here.grounded {
                0.0
            } else {
                // In time for the landing, a few steps ahead.
                let step = CLOSE_IN.min(self.offset.abs());
                self.offset - step * self.offset.signum()
            };
        }
    }

    /// Resting on top of Lola: one step aside, where there is floor.
    fn make_room(&mut self, level: &Level, player: &Player) -> bool {
        let gap = self.feet.x - player.feet().x;
        if gap.abs() >= REST_GAP || (self.feet.y - player.feet().y).abs() > 1.0 {
            return false;
        }
        let away = if gap < 0.0 {
            -1.0
        } else if gap > 0.0 {
            1.0
        } else {
            -player.facing().sign()
        };
        let aside = |dir: f32| {
            let feet = Vec2::new(self.feet.x + dir * SIDESTEP_SPEED * TICK, self.feet.y);
            let edge = feet.x + dir * CAT_W * 0.5;
            let clear = !level.is_solid(tile_coord(edge), tile_coord(feet.y - 1.0))
                && level.supports(tile_coord(edge), tile_coord(feet.y + 1.0));
            clear.then_some((dir, feet))
        };
        // Past Lola only from her very spot, or from over the edge of a ledge:
        // otherwise it would pace to and fro.
        let may_cross = gap == 0.0 || !has_floor(level, self.feet);
        let step = aside(away).or_else(|| may_cross.then(|| aside(-away)).flatten());
        let Some((dir, feet)) = step else {
            return false;
        };
        self.feet = feet;
        self.offset = feet.x - self.here.feet.x;
        self.facing = if dir < 0.0 {
            Facing::Left
        } else {
            Facing::Right
        };
        self.anim = FamiliarAnim::Run;
        true
    }

    /// Picks what to do with a command: an enemy ahead first, then coins.
    fn send(
        &mut self,
        level: &Level,
        player: &Player,
        enemies: &[Enemy],
        coins: &[Coin],
        events: &mut Vec<GameEvent>,
    ) {
        // Where Lola just jumped past something the cat is still behind it:
        // then it starts from her side instead, in a puff.
        let starts = [self.center(), player.center()];
        let prey = self
            .prey(level, player, enemies)
            .map(|(from, enemy)| (from, Errand::Pounce { enemy }));
        let plan = prey.or_else(|| {
            starts.iter().find_map(|&from| {
                let coin = self.nearest_coin(level, player, coins, from, None)?;
                let left = CAT_MAX_COINS - 1;
                Some((from, Errand::Fetch { coin, left }))
            })
        });
        if let Some((from, errand)) = plan {
            if from != self.center() {
                self.puff(events);
                self.feet = Vec2::new(from.x, from.y + CAT_H * 0.5);
                self.puff(events);
            }
            self.errand = errand;
            self.leap = None;
            events.push(GameEvent::CatSent {
                x: from.x,
                y: from.y,
            });
            return;
        }
        let c = self.center();
        events.push(GameEvent::CatIdle { x: c.x, y: c.y });
    }

    /// The uncollected coin nearest to `from` that is in Lola's reach and
    /// that the cat can get to. `but` was just dealt with.
    fn nearest_coin(
        &self,
        level: &Level,
        player: &Player,
        coins: &[Coin],
        from: Vec2,
        but: Option<usize>,
    ) -> Option<usize> {
        coins
            .iter()
            .enumerate()
            .filter(|(i, c)| {
                !c.collected()
                    && Some(*i) != but
                    && distance(c.center(), player.center()) <= CAT_REACH
                    && path_clear(level, from, c.center())
            })
            .min_by(|(_, a), (_, b)| {
                distance(a.center(), from).total_cmp(&distance(b.center(), from))
            })
            .map(|(i, _)| i)
    }

    fn head_back(&mut self) {
        self.errand = Errand::Return {
            ticks: RETURN_TICKS,
        };
        self.leap = None;
    }

    /// Back at Lola's heels: the cooldown starts.
    fn settle(&mut self) {
        self.feet = self.here.feet;
        self.errand = Errand::Follow;
        self.leap = None;
        self.cooldown = CAT_COOLDOWN_TICKS;
    }

    /// One step of a leap toward the centre `to`.
    fn leap_to(&mut self, level: &Level, to: Vec2) -> Progress {
        let from = self.center();
        let mut leap = self.leap.unwrap_or_else(|| {
            let mut leap = Leap::new(from, to);
            if matches!(self.errand, Errand::Return { .. }) && walkable(level, from, to) {
                leap.lift = 0.0;
            }
            leap
        });
        if !path_clear(level, leap.at, to) {
            return Progress::Blocked;
        }
        let arrived = leap.advance(to);
        let c = leap.shown(level, to);
        if (to.x - from.x).abs() > 1.0 {
            self.facing = if to.x < from.x {
                Facing::Left
            } else {
                Facing::Right
            };
        }
        self.feet = Vec2::new(c.x, c.y + CAT_H * 0.5);
        let below = tile_coord(self.feet.y + 2.0);
        self.anim = if leap.lift == 0.0 && level.supports(tile_coord(c.x), below) {
            FamiliarAnim::Run
        } else {
            FamiliarAnim::Leap
        };
        self.leap = Some(leap);
        if arrived {
            Progress::Arrived
        } else {
            Progress::Going
        }
    }

    fn puff(&self, events: &mut Vec<GameEvent>) {
        let c = self.center();
        events.push(GameEvent::CatPuffed { x: c.x, y: c.y });
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Progress {
    Going,
    Arrived,
    Blocked,
}

/// The harmful enemy nearest to Lola, in front of her and within reach, that
/// can be got to from `from`.
fn nearest_enemy(level: &Level, player: &Player, enemies: &[Enemy], from: Vec2) -> Option<u32> {
    let lola = player.center();
    enemies
        .iter()
        .filter(|e| {
            let c = e.aabb().center();
            e.is_harmful()
                && (c.x - lola.x) * player.facing().sign() >= -PLAYER_W * 0.5
                && distance(c, lola) <= CAT_REACH
                && path_clear(level, from, c)
        })
        .min_by(|a, b| {
            distance(a.aabb().center(), lola).total_cmp(&distance(b.aabb().center(), lola))
        })
        .map(Enemy::id)
}

fn centre_of(feet: Vec2) -> Vec2 {
    Vec2::new(feet.x, feet.y - CAT_H * 0.5)
}

fn distance(a: Vec2, b: Vec2) -> f32 {
    let (dx, dy) = (a.x - b.x, a.y - b.y);
    (dx * dx + dy * dy).sqrt()
}

/// A small box centred on `c` touches no solid tile.
fn fits(level: &Level, c: Vec2) -> bool {
    [
        (-PROBE, -PROBE),
        (PROBE, -PROBE),
        (-PROBE, PROBE),
        (PROBE, PROBE),
    ]
    .iter()
    .all(|(dx, dy)| !level.is_solid(tile_coord(c.x + dx), tile_coord(c.y + dy)))
}

/// The cat's box, standing at `feet`, overlaps a solid tile.
fn in_solid(level: &Level, feet: Vec2) -> bool {
    let body = Aabb::standing_on(feet, CAT_W, CAT_H);
    let (c0, c1) = body.tile_cols();
    let (r0, r1) = body.tile_rows();
    (r0..=r1).any(|ty| (c0..=c1).any(|tx| level.is_solid(tx, ty)))
}

/// There is floor under the middle of `feet`.
fn has_floor(level: &Level, feet: Vec2) -> bool {
    level.supports(tile_coord(feet.x), tile_coord(feet.y + 1.0))
}

/// Points every few pixels from `a` to `b`, both included.
fn along(a: Vec2, b: Vec2) -> impl Iterator<Item = Vec2> {
    let n = (distance(a, b) / 6.0).ceil().clamp(1.0, 1000.0) as u32;
    (0..=n).map(move |i| {
        let t = i as f32 / n as f32;
        Vec2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
    })
}

/// The cat fits all the way from `a` to `b` in a straight line.
fn path_clear(level: &Level, a: Vec2, b: Vec2) -> bool {
    along(a, b).all(|p| fits(level, p))
}

/// The way from `a` to `b` (centres) is level, with floor all along.
fn walkable(level: &Level, a: Vec2, b: Vec2) -> bool {
    (a.y - b.y).abs() < 8.0
        && along(a, b).all(|p| level.supports(tile_coord(p.x), tile_coord(p.y + CAT_H * 0.5 + 6.0)))
}
