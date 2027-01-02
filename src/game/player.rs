//! The player: movement feel, jumping, damage reactions and the death pop.
//!
//! All tuning is in the constants below, in pixels and seconds (y down).
//! Timers that need exact, testable lengths are counted in ticks
//! ([`TICK`] = 1/120 s).

use super::character::{
    Character, BOUNCE_MIN_IMPACT, BOUNCE_SPEED, DASH_COOLDOWN_TICKS, DASH_SPEED, DASH_TICKS,
    LOLA_AIR_ACCEL, LOLA_AIR_TURN_ACCEL, REBOUND_SPEED, REBOUND_TICKS, SLAM_SPEED,
};
use super::level::{Cell, Level, Tile};
use super::physics::{move_body, tile_coord, Aabb, Facing, Vec2};
use super::{Input, TICK};
use crate::events::GameEvent;

/// Collision box width.
pub const PLAYER_W: f32 = 22.0;
/// Collision box height (under one tile, so one-tile gaps can be walked into).
pub const PLAYER_H: f32 = 30.0;

/// Top speed walking.
pub const WALK_SPEED: f32 = 210.0;
/// Top speed with the run button held.
pub const RUN_SPEED: f32 = 330.0;
/// Speeding up on the ground.
pub const GROUND_ACCEL: f32 = 1500.0;
/// Slowing down on the ground with no direction held.
pub const GROUND_DECEL: f32 = 1900.0;
/// Reversing on the ground: much quicker than speeding up, for a snappy turn.
pub const TURN_ACCEL: f32 = 3600.0;
/// Speeding up in the air.
pub const AIR_ACCEL: f32 = 1000.0;
/// Reversing in the air.
pub const AIR_TURN_ACCEL: f32 = 1800.0;
/// Slowing down in the air with no direction held (momentum carries).
pub const AIR_DECEL: f32 = 250.0;
/// Slowing down to the top speed with a direction held: from a run to a walk
/// when run is let go, and from what a technique gave. Above a run it never
/// takes more than letting go would (see [`Player::update`]).
pub const OVERSPEED_DECEL: f32 = 700.0;
/// On ice, the share of the ground's acceleration that is left...
pub const ICE_ACCEL: f32 = 0.4;
/// ...and of its braking, with no direction held or reversing.
pub const ICE_BRAKE: f32 = 0.16;
/// Below this speed a reversing player is turning, not skidding.
pub const SKID_MIN_SPEED: f32 = 60.0;

/// Gravity when falling, or rising without the jump button held.
pub const GRAVITY: f32 = 3000.0;
/// Gravity while rising from a jump with the button still held: a held jump
/// floats higher.
pub const GRAVITY_JUMP_HELD: f32 = 2100.0;
/// Upward speed of a jump from standing. A held jump rises about 4 tiles.
pub const JUMP_SPEED: f32 = 735.0;
/// Extra jump speed at full run speed (scaled by the horizontal speed).
pub const RUN_JUMP_BONUS: f32 = 50.0;
/// Letting go of jump while rising faster than this cuts the speed to it:
/// a tapped jump is a short hop.
pub const JUMP_CUT_SPEED: f32 = 380.0;
/// Terminal fall speed.
pub const MAX_FALL_SPEED: f32 = 900.0;

/// Coyote time: a jump still works this many ticks after walking off a ledge
/// (0.1 s).
pub const COYOTE_TICKS: u32 = 12;
/// Jump buffering: a jump pressed this many ticks before landing still
/// happens on touchdown (about 0.12 s).
pub const JUMP_BUFFER_TICKS: u32 = 14;

/// Upward speed after stomping an enemy.
pub const STOMP_BOUNCE_SPEED: f32 = 460.0;
/// Upward speed after stomping an enemy with jump held.
pub const STOMP_BOUNCE_HELD_SPEED: f32 = 760.0;

/// Upward speed off a spring, whatever the player does with jump: about 7 tiles.
pub const SPRING_SPEED: f32 = 1150.0;

/// Knockback when hurt: away from what hit, and up.
pub const KNOCKBACK_X: f32 = 220.0;
pub const KNOCKBACK_Y: f32 = 380.0;
/// Controls ignored after a hit (0.25 s).
pub const HURT_STUN_TICKS: u32 = 30;
/// Invulnerability after a hit (1.5 s). Draw the player blinking.
pub const INVULN_TICKS: u32 = 180;

/// The whole death sequence, before a respawn or game over (1.2 s).
pub const DEATH_TICKS: u32 = 144;
/// The player hangs frozen this long after dying, then pops up and falls off
/// the screen (not after a pit death: they are already gone).
pub const DEATH_FREEZE_TICKS: u32 = 36;
/// Upward speed of the death pop.
pub const DEATH_POP_SPEED: f32 = 560.0;

/// What to draw for the player this step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlayerAnim {
    Idle,
    Walk,
    /// Faster than walking speed.
    Run,
    /// Reversing on the ground while still moving the other way.
    Skid,
    /// In the air, going up.
    Jump,
    /// In the air, going down.
    Fall,
    /// Knocked back by a hit; controls are ignored.
    Hurt,
    Dead,
    /// Mid-dash (Lola only).
    Dash,
}

/// How a life was lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeathCause {
    /// An enemy or spikes with no heart left.
    Hit,
    /// Fell below the bottom of the map.
    Pit,
    /// The level timer ran out.
    Timeout,
}

/// The player character. Read it through the accessors; the world moves it.
#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub(crate) body: Aabb,
    pub(crate) vel: Vec2,
    pub(crate) facing: Facing,
    pub(crate) on_ground: bool,
    pub(crate) coyote: u32,
    pub(crate) jump_buffer: u32,
    /// Rising from a jump of the player's own; the held/released jump rules
    /// apply until the apex.
    pub(crate) jump_rising: bool,
    /// Taken over in the middle of a jump: it counts as held until the player
    /// presses jump, or the rise ends.
    pub(crate) jump_kept: bool,
    pub(crate) invuln: u32,
    pub(crate) stun: u32,
    pub(crate) skidding: bool,
    pub(crate) death: Option<(DeathCause, u32)>,
    /// Bottom edge at the start of the last step (for stomps).
    pub(crate) prev_bottom: f32,
    pub(crate) character: Character,
    /// Ticks of the running dash left (0 = not dashing).
    pub(crate) dash_left: u32,
    /// Ticks after a dash before the next may start.
    pub(crate) dash_cooldown: u32,
    /// The moving platform under the feet, by its place in the level's list.
    /// While there, `vel` is relative to it.
    pub(crate) riding: Option<usize>,
    /// The wall Lola touches, or just touched, in the air.
    pub(crate) wall: Option<Wall>,
    /// Sides she rebounded off since she last stood, stomped or was thrown up:
    /// a wall on her left, a wall on her right.
    pub(crate) rebounded: [bool; 2],
    /// Nico landed hard on the last step: a jump taken now is a bounce.
    pub(crate) heavy_landing: bool,
    /// Nico is slamming down.
    pub(crate) slamming: bool,
    /// Where the slam came down on something on this step.
    pub(crate) slam_hit: Option<Aabb>,
    /// The head met something on this step.
    pub(crate) bumped: bool,
    /// Where the feet last stood on the level itself, not on a moving platform.
    pub(crate) stood: Vec2,
}

/// A wall touched in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Wall {
    /// Which side of the hero it is on.
    side: Facing,
    /// Ticks it still counts.
    left: u32,
    /// The speed the hero met it with, and the ticks that still counts.
    speed: f32,
    speed_left: u32,
}

impl Player {
    /// A player standing with their feet at `feet` (bottom-centre, px).
    pub fn spawn(feet: Vec2) -> Player {
        Player::spawn_as(feet, Character::Nico)
    }

    /// Like [`Player::spawn`], as `character`.
    pub fn spawn_as(feet: Vec2, character: Character) -> Player {
        let body = Aabb::standing_on(feet, PLAYER_W, PLAYER_H);
        Player {
            body,
            vel: Vec2::ZERO,
            facing: Facing::Right,
            on_ground: true,
            coyote: COYOTE_TICKS,
            jump_buffer: 0,
            jump_rising: false,
            jump_kept: false,
            invuln: 0,
            stun: 0,
            skidding: false,
            death: None,
            prev_bottom: body.bottom(),
            character,
            dash_left: 0,
            dash_cooldown: 0,
            riding: None,
            wall: None,
            rebounded: [false; 2],
            heavy_landing: false,
            slamming: false,
            slam_hit: None,
            bumped: false,
            stood: feet,
        }
    }

    /// The collision box (top-left, size), in pixels.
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

    pub fn center(&self) -> Vec2 {
        self.body.center()
    }

    /// Velocity in px/s (y down).
    pub fn velocity(&self) -> Vec2 {
        self.vel
    }

    pub fn facing(&self) -> Facing {
        self.facing
    }

    /// Standing on something this step.
    pub fn on_ground(&self) -> bool {
        self.on_ground
    }

    /// Controls are ignored, after a hit.
    pub fn is_stunned(&self) -> bool {
        self.stun > 0
    }

    /// Slamming down (Nico only).
    pub fn is_slamming(&self) -> bool {
        self.slamming
    }

    /// Standing on a moving platform.
    pub fn is_riding(&self) -> bool {
        self.riding.is_some()
    }

    /// A jump pressed now, in the air, goes off a wall.
    pub fn can_rebound(&self) -> bool {
        !self.on_ground
            && self.coyote == 0
            && self.stun == 0
            && self
                .wall
                .is_some_and(|w| !self.rebounded[usize::from(w.side == Facing::Right)])
    }

    /// Which character this is.
    pub fn character(&self) -> Character {
        self.character
    }

    /// In the middle of a dash.
    pub fn is_dashing(&self) -> bool {
        self.dash_left > 0
    }

    /// Enemies and spikes cannot hurt the player now. Blink while true.
    pub fn is_invulnerable(&self) -> bool {
        self.invuln > 0
    }

    /// Seconds of invulnerability left (0 when vulnerable).
    pub fn invulnerable_secs(&self) -> f32 {
        self.invuln as f32 * TICK
    }

    pub fn is_dead(&self) -> bool {
        self.death.is_some()
    }

    pub fn death_cause(&self) -> Option<DeathCause> {
        self.death.map(|(cause, _)| cause)
    }

    /// How far through the death sequence, 0 to 1; `None` while alive.
    pub fn death_progress(&self) -> Option<f32> {
        self.death
            .map(|(_, t)| (t as f32 / DEATH_TICKS as f32).min(1.0))
    }

    /// What to draw.
    pub fn anim(&self) -> PlayerAnim {
        if self.is_dead() {
            PlayerAnim::Dead
        } else if self.is_dashing() {
            PlayerAnim::Dash
        } else if self.stun > 0 {
            PlayerAnim::Hurt
        } else if !self.on_ground {
            if self.vel.y < 0.0 {
                PlayerAnim::Jump
            } else {
                PlayerAnim::Fall
            }
        } else if self.skidding {
            PlayerAnim::Skid
        } else if self.vel.x.abs() < 5.0 {
            PlayerAnim::Idle
        } else if self.vel.x.abs() > WALK_SPEED + 1.0 {
            PlayerAnim::Run
        } else {
            PlayerAnim::Walk
        }
    }

    /// Moving downwards this step (a stomp needs it).
    pub(crate) fn is_descending(&self) -> bool {
        self.vel.y > 0.0 || self.body.bottom() > self.prev_bottom
    }

    pub(crate) fn death_finished(&self) -> bool {
        matches!(self.death, Some((_, t)) if t >= DEATH_TICKS)
    }

    /// One step of control and physics. Pushes [`GameEvent::Jumped`],
    /// [`GameEvent::Bounced`], [`GameEvent::Rebounded`],
    /// [`GameEvent::Landed`], [`GameEvent::DashStarted`],
    /// [`GameEvent::DashEnded`] and [`GameEvent::Sprung`]. `clock` is where the
    /// platforms are before the step.
    pub(crate) fn update(
        &mut self,
        level: &Level,
        clock: u32,
        input: &Input,
        events: &mut Vec<GameEvent>,
    ) {
        if self.death.is_some() {
            self.update_dead();
            return;
        }
        self.slam_hit = None;
        if self.on_ground && self.riding.is_none() {
            self.stood = self.body.feet();
        }
        self.prev_bottom = self.body.bottom();
        self.ride(level, clock);
        self.invuln = self.invuln.saturating_sub(1);
        let stunned = self.stun > 0;
        self.stun = self.stun.saturating_sub(1);

        // Dash (Lola): a press starts one when idle, off cooldown and not
        // stunned; any other press is dropped, not buffered.
        let can_dash = self.character == Character::Lola
            && input.dash_pressed
            && !stunned
            && self.dash_left == 0
            && self.dash_cooldown == 0;
        self.dash_cooldown = self.dash_cooldown.saturating_sub(1);
        if can_dash {
            self.dash_left = DASH_TICKS;
            let c = self.body.center();
            events.push(GameEvent::DashStarted {
                x: c.x,
                y: c.y,
                facing_right: self.facing == Facing::Right,
            });
        }
        let dashing = self.dash_left > 0;

        // Horizontal: accelerate toward the target speed, quicker when reversing.
        let dir = if stunned {
            0.0
        } else {
            match (input.left, input.right) {
                (true, false) => -1.0,
                (false, true) => 1.0,
                _ => 0.0,
            }
        };
        self.skidding = false;
        let on_tiles = self.on_ground && self.riding.is_none();
        let (grip, brake) = if on_tiles && on_ice(level, self.body) {
            (ICE_ACCEL, ICE_BRAKE)
        } else {
            (1.0, 1.0)
        };
        let letting_go = if self.on_ground {
            GROUND_DECEL * brake
        } else {
            AIR_DECEL
        };
        if dashing {
            // Never slower than the hero already goes that way.
            let speed = (self.vel.x * self.facing.sign()).max(DASH_SPEED);
            self.vel.x = speed * self.facing.sign();
        } else if dir != 0.0 {
            self.facing = if dir < 0.0 {
                Facing::Left
            } else {
                Facing::Right
            };
            let max = if input.run { RUN_SPEED } else { WALK_SPEED };
            let reversing = self.vel.x * dir < 0.0;
            let accel = match (self.on_ground, reversing) {
                (true, false) => GROUND_ACCEL * grip,
                (true, true) => TURN_ACCEL * brake,
                (false, false) if self.character == Character::Lola => LOLA_AIR_ACCEL,
                (false, true) if self.character == Character::Lola => LOLA_AIR_TURN_ACCEL,
                (false, false) => AIR_ACCEL,
                (false, true) => AIR_TURN_ACCEL,
            };
            let rate = if self.vel.x * dir > RUN_SPEED {
                OVERSPEED_DECEL.min(letting_go)
            } else if self.vel.x * dir > max {
                OVERSPEED_DECEL
            } else {
                accel
            };
            self.vel.x = approach(self.vel.x, dir * max, rate * TICK);
            self.skidding = self.on_ground && reversing && self.vel.x.abs() > SKID_MIN_SPEED;
        } else {
            self.vel.x = approach(self.vel.x, 0.0, letting_go * TICK);
        }

        // Jump, with buffering and coyote time.
        if input.jump_pressed {
            self.jump_buffer = JUMP_BUFFER_TICKS;
        }
        if self.jump_buffer > 0 && !stunned && !dashing && (self.on_ground || self.coyote > 0) {
            let bonus = RUN_JUMP_BONUS * (self.vel.x.abs() / RUN_SPEED).min(1.0);
            let bounces = self.heavy_landing && self.on_ground;
            let speed = if bounces { BOUNCE_SPEED } else { JUMP_SPEED };
            self.vel.y = -(speed + bonus);
            self.on_ground = false;
            self.coyote = 0;
            self.jump_buffer = 0;
            self.jump_rising = true;
            let feet = self.body.feet();
            events.push(if bounces {
                GameEvent::Bounced {
                    x: feet.x,
                    y: feet.y,
                }
            } else {
                GameEvent::Jumped
            });
        } else if self.jump_buffer > 0 && !stunned && !dashing && self.can_rebound() {
            self.rebound(events);
        } else {
            self.jump_buffer = self.jump_buffer.saturating_sub(1);
        }

        self.heavy_landing = false;

        // Slam (Nico): straight down, whatever he was doing in the air.
        if input.slam_pressed
            && self.character == Character::Nico
            && !self.on_ground
            && !stunned
            && !self.slamming
        {
            self.slamming = true;
            self.jump_rising = false;
            self.coyote = 0;
            let c = self.body.center();
            events.push(GameEvent::SlamStarted { x: c.x, y: c.y });
        }

        // Variable height: releasing jump while rising cuts the rise short.
        self.jump_kept &= self.jump_rising && !input.jump;
        if self.jump_rising && !dashing {
            if self.vel.y >= 0.0 {
                self.jump_rising = false;
            } else if !input.jump && !self.jump_kept {
                self.vel.y = self.vel.y.max(-JUMP_CUT_SPEED);
                self.jump_rising = false;
            }
        }
        let gravity = if self.jump_rising {
            GRAVITY_JUMP_HELD
        } else {
            GRAVITY
        };
        self.vel.y = if dashing {
            // Flat: no gravity. A grounded dash still presses down a hair so
            // the floor keeps reporting contact.
            if self.on_ground {
                GRAVITY * TICK
            } else {
                0.0
            }
        } else if self.slamming {
            SLAM_SPEED
        } else {
            (self.vel.y + gravity * TICK).min(MAX_FALL_SPEED)
        };

        let impact = self.vel.y;
        let was_on_ground = self.on_ground;
        let speed = self.vel.x.abs();
        let mut hit = move_body(level, &mut self.body, &mut self.vel, TICK);
        hit.down |= self.meet_platforms(level, clock, hit.down);
        self.bumped = hit.up;
        if hit.up {
            self.jump_rising = false;
        }
        self.on_ground = hit.down;
        if dashing {
            self.vel.y = 0.0;
            if hit.left || hit.right {
                self.end_dash(events);
            } else if self.dash_left == 1 {
                // The speed stays the hero's: it decays from the next step.
                self.end_dash(events);
            } else {
                self.dash_left -= 1;
            }
        }
        if self.slamming && self.on_ground {
            // At a run he slides a little on: what he met first is what he hit.
            let at = Aabb {
                x: hit.down_x.unwrap_or(self.body.x),
                ..self.body
            };
            self.slam_hit = Some(at);
            if self.riding.is_none() && breaks_through(level, at) {
                // The world takes the blocks away: nothing stopped him.
                self.on_ground = false;
                self.vel.y = SLAM_SPEED;
                return;
            }
            self.slamming = false;
        }
        if self.on_ground && on_spring(level, self.body) {
            self.spring(events);
            return;
        }
        if self.on_ground && !was_on_ground {
            events.push(GameEvent::Landed { speed: impact });
            self.heavy_landing = self.character == Character::Nico && impact >= BOUNCE_MIN_IMPACT;
        }
        self.touch_wall(level, speed);
        if self.on_ground {
            self.coyote = COYOTE_TICKS;
            self.rebounded = [false; 2];
        } else {
            self.coyote = self.coyote.saturating_sub(1);
        }
    }

    /// Stops a running dash (done, wall, hurt or death): starts the cooldown
    /// and pushes [`GameEvent::DashEnded`]. Nothing when not dashing.
    pub(crate) fn end_dash(&mut self, events: &mut Vec<GameEvent>) {
        if self.dash_left == 0 {
            return;
        }
        self.dash_left = 0;
        self.dash_cooldown = DASH_COOLDOWN_TICKS;
        let c = self.body.center();
        events.push(GameEvent::DashEnded { x: c.x, y: c.y });
    }

    /// Remembers the wall beside Lola in the air; `speed` is what she came with.
    fn touch_wall(&mut self, level: &Level, speed: f32) {
        if self.character != Character::Lola || self.on_ground {
            self.wall = None;
            return;
        }
        let (r0, r1) = self.body.tile_rows();
        let solid = |x: f32| (r0..=r1).any(|row| level.is_solid(tile_coord(x), row));
        let side = if solid(self.body.right() + 0.5) {
            Some(Facing::Right)
        } else if solid(self.body.left() - 0.5) {
            Some(Facing::Left)
        } else {
            None
        };
        self.wall = match (side, self.wall) {
            // Still there, not met again.
            (Some(side), Some(wall)) if wall.side == side && wall.left == REBOUND_TICKS => {
                Some(Wall {
                    speed_left: wall.speed_left.saturating_sub(1),
                    ..wall
                })
            }
            (Some(side), _) => Some(Wall {
                side,
                left: REBOUND_TICKS,
                speed,
                speed_left: REBOUND_TICKS,
            }),
            (None, Some(wall)) if wall.left > 1 => Some(Wall {
                left: wall.left - 1,
                speed_left: wall.speed_left.saturating_sub(1),
                ..wall
            }),
            (None, _) => None,
        };
    }

    /// Off the wall: up, and away at a run or as fast as she came.
    fn rebound(&mut self, events: &mut Vec<GameEvent>) {
        let Some(wall) = self.wall.take() else {
            return;
        };
        let came = if wall.speed_left > 0 { wall.speed } else { 0.0 };
        self.facing = wall.side.flipped();
        self.vel = Vec2::new(self.facing.sign() * came.max(RUN_SPEED), -REBOUND_SPEED);
        self.rebounded[usize::from(wall.side == Facing::Right)] = true;
        self.jump_buffer = 0;
        self.jump_rising = true;
        events.push(GameEvent::Rebounded {
            x: self.body.center_x() + wall.side.sign() * self.body.w * 0.5,
            y: self.body.center_y(),
        });
    }

    /// Goes where the platform underfoot goes, as far as the tiles let it.
    fn ride(&mut self, level: &Level, clock: u32) {
        if !self.on_ground {
            // Off it since the last step, by a stomp's bounce.
            if let Some(i) = self.riding.take() {
                self.vel.x += level.platforms()[i].motion(clock).x / TICK;
            }
        }
        if let Some(platform) = self.riding.and_then(|i| level.platforms().get(i)) {
            let mut motion = platform.motion(clock);
            move_body(level, &mut self.body, &mut motion, 1.0);
        }
    }

    /// Lands on a platform, stays on it or leaves it, after the step's own motion
    /// (`landed`: onto a tile). Returns whether the hero stands on one.
    fn meet_platforms(&mut self, level: &Level, clock: u32, landed: bool) -> bool {
        let holds = |i: &usize| {
            let p = &level.platforms()[*i];
            let (before, top) = (p.position(clock).y, p.position(clock + 1).y);
            let mut standing = self.body;
            standing.y = top - standing.h;
            let bottom = self.body.bottom();
            self.prev_bottom <= before + 0.01
                && p.spans(clock + 1, &self.body)
                && bottom >= top
                // A floor at the same height is the one to stand on.
                && !(landed && bottom <= top + 0.01)
                // Never pushed into a ceiling: it goes by instead.
                && !overlaps_solid(level, &standing)
        };
        // The one underfoot first: paths may cross.
        let on = self
            .riding
            .filter(holds)
            .or_else(|| (0..level.platforms().len()).find(holds));
        if on != self.riding {
            let speed =
                |i: Option<usize>| i.map_or(Vec2::ZERO, |i| level.platforms()[i].motion(clock));
            let (left, met) = (speed(self.riding), speed(on));
            self.vel.x += (left.x - met.x) / TICK;
            // Up only: a sinking platform takes nothing from a jump. Stepping
            // off onto a floor is no jump.
            if !landed {
                self.vel.y += left.y.min(0.0) / TICK;
            }
            self.riding = on;
        }
        if let Some(i) = on {
            self.body.y = level.platforms()[i].position(clock + 1).y - self.body.h;
            self.vel.y = 0.0;
        }
        on.is_some()
    }

    /// Off a spring: up at a fixed speed, a dash over, its horizontal speed kept.
    /// A jump pressed around now counts for nothing, so it cannot cut the launch.
    fn spring(&mut self, events: &mut Vec<GameEvent>) {
        let feet = self.throw_up(events);
        events.push(GameEvent::Sprung {
            x: feet.x,
            y: feet.y,
        });
    }

    /// Nico's slam beside her throws her up, as a spring would.
    pub(crate) fn launch(&mut self, events: &mut Vec<GameEvent>) {
        let feet = self.throw_up(events);
        events.push(GameEvent::Launched {
            x: feet.x,
            y: feet.y,
        });
    }

    /// Returns where the feet left from.
    fn throw_up(&mut self, events: &mut Vec<GameEvent>) -> Vec2 {
        self.end_dash(events);
        self.vel.y = -SPRING_SPEED;
        self.on_ground = false;
        self.coyote = 0;
        self.jump_buffer = 0;
        self.jump_rising = false;
        self.rebounded = [false; 2];
        self.wall = None;
        self.body.feet()
    }

    fn update_dead(&mut self) {
        let Some((cause, ticks)) = self.death else {
            return;
        };
        let ticks = ticks + 1;
        self.death = Some((cause, ticks));
        if cause == DeathCause::Pit {
            return;
        }
        if ticks == DEATH_FREEZE_TICKS {
            self.vel = Vec2::new(0.0, -DEATH_POP_SPEED);
        }
        if ticks >= DEATH_FREEZE_TICKS {
            self.vel.y = (self.vel.y + GRAVITY * TICK).min(MAX_FALL_SPEED);
            self.body.y += self.vel.y * TICK;
        }
    }

    /// Bounce off a stomped enemy.
    pub(crate) fn bounce(&mut self, jump_held: bool) {
        self.vel.y = -if jump_held {
            STOMP_BOUNCE_HELD_SPEED
        } else {
            STOMP_BOUNCE_SPEED
        };
        self.on_ground = false;
        self.coyote = 0;
        // A press meant for the bounce is not one for a wall nearby.
        self.jump_buffer = 0;
        self.jump_rising = false;
        self.slamming = false;
        self.rebounded = [false; 2];
    }

    /// Lose a heart: knockback away from `source_x`, stun, invulnerability.
    pub(crate) fn hurt(&mut self, source_x: f32) {
        let away = if self.body.center_x() < source_x {
            -1.0
        } else if self.body.center_x() > source_x {
            1.0
        } else {
            -self.facing.sign()
        };
        self.vel = Vec2::new(away * KNOCKBACK_X, -KNOCKBACK_Y);
        self.on_ground = false;
        self.coyote = 0;
        self.jump_buffer = 0;
        self.jump_rising = false;
        self.slamming = false;
        // The knockback is the whole of the speed.
        self.riding = None;
        self.invuln = INVULN_TICKS;
        self.stun = HURT_STUN_TICKS;
    }

    pub(crate) fn die(&mut self, cause: DeathCause) {
        self.death = Some((cause, 0));
        self.vel = Vec2::ZERO;
        self.invuln = 0;
        self.stun = 0;
        self.jump_rising = false;
        self.slamming = false;
        self.skidding = false;
    }
}

/// Standing on ice: under the middle of `body`, or under an edge over air.
fn on_ice(level: &Level, body: Aabb) -> bool {
    let row = tile_coord(body.bottom() + 1.0);
    let at = |x: f32| level.tile(tile_coord(x), row);
    let middle = at(body.center_x());
    if middle.supports() {
        return middle == Tile::Ice;
    }
    at(body.left()) == Tile::Ice || at(body.right()) == Tile::Ice
}

/// The cells right under a standing `body`.
pub(crate) fn under_feet(body: Aabb) -> impl Iterator<Item = Cell> {
    let (c0, c1) = body.tile_cols();
    let row = tile_coord(body.bottom() + 1.0);
    (c0..=c1).map(move |col| Cell::new(col, row))
}

/// Cracked blocks, and nothing else, hold `body` up.
fn breaks_through(level: &Level, body: Aabb) -> bool {
    let mut holding = under_feet(body)
        .map(|c| level.tile(c.x, c.y))
        .filter(|tile| tile.supports())
        .peekable();
    holding.peek().is_some() && holding.all(|tile| tile == Tile::Cracked)
}

/// Some part of `body` is inside a solid tile.
fn overlaps_solid(level: &Level, body: &Aabb) -> bool {
    let ((c0, c1), (r0, r1)) = (body.tile_cols(), body.tile_rows());
    (r0..=r1).any(|ty| (c0..=c1).any(|tx| level.is_solid(tx, ty)))
}

/// A spring under any part of a standing `body`.
fn on_spring(level: &Level, body: Aabb) -> bool {
    let (c0, c1) = body.tile_cols();
    let row = tile_coord(body.bottom() + 1.0);
    (c0..=c1).any(|col| level.tile(col, row) == Tile::Spring)
}

/// Moves `v` toward `target` by at most `step`.
fn approach(v: f32, target: f32, step: f32) -> f32 {
    if v < target {
        (v + step).min(target)
    } else {
        (v - step).max(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::level::TILE;

    const FLAT: &str = "\
........................
........................
........................
........................
........................
........................
P.......................
########################";

    /// A ledge: ground ends after column 5, a pit beyond.
    const LEDGE: &str = "\
..........
..........
..........
..........
..........
..........
..P.......
######....";

    struct Rig {
        level: Level,
        player: Player,
        events: Vec<GameEvent>,
    }

    impl Rig {
        fn new(map: &str) -> Rig {
            let level = Level::parse(map).unwrap();
            let player = Player::spawn(level.player_start().floor());
            Rig {
                level,
                player,
                events: Vec::new(),
            }
        }

        fn step(&mut self, input: Input) {
            self.player.update(&self.level, 0, &input, &mut self.events);
        }

        /// Lifts the player `height` px into the air, falling, with no
        /// coyote time left (as if they had been airborne a while).
        fn drop_from(&mut self, height: f32) {
            self.player.body.y -= height;
            self.player.on_ground = false;
            self.player.coyote = 0;
        }

        fn steps(&mut self, input: Input, n: usize) {
            for _ in 0..n {
                self.step(input);
            }
        }

        fn count(&self, pred: impl Fn(&GameEvent) -> bool) -> usize {
            self.events.iter().filter(|e| pred(e)).count()
        }
    }

    fn jump_press() -> Input {
        Input {
            jump: true,
            jump_pressed: true,
            ..Input::default()
        }
    }

    fn held() -> Input {
        Input {
            jump: true,
            ..Input::default()
        }
    }

    #[test]
    fn standing_still_emits_nothing() {
        let mut rig = Rig::new(FLAT);
        rig.steps(Input::default(), 240);
        assert!(rig.events.is_empty(), "{:?}", rig.events);
        assert!(rig.player.on_ground());
        assert_eq!(rig.player.anim(), PlayerAnim::Idle);
        assert_eq!(rig.player.feet(), Cell::new(0, 6).floor());
    }

    #[test]
    fn landing_sets_on_ground_and_emits_landed_once() {
        let mut rig = Rig::new(FLAT);
        rig.drop_from(3.0 * TILE);
        rig.steps(Input::default(), 240);
        assert!(rig.player.on_ground());
        assert_eq!(rig.player.aabb().bottom(), 7.0 * TILE);
        let landed: Vec<_> = rig
            .events
            .iter()
            .filter_map(|e| match e {
                GameEvent::Landed { speed } => Some(*speed),
                _ => None,
            })
            .collect();
        assert_eq!(landed.len(), 1, "{:?}", rig.events);
        assert!(landed[0] > 400.0, "impact speed reported: {}", landed[0]);
        assert_eq!(rig.count(|e| *e == GameEvent::Jumped), 0);
    }

    #[test]
    fn jump_emits_jumped_then_landed() {
        let mut rig = Rig::new(FLAT);
        rig.step(jump_press());
        assert!(!rig.player.on_ground());
        assert_eq!(rig.events, vec![GameEvent::Jumped]);
        rig.steps(held(), 200);
        assert!(rig.player.on_ground());
        assert_eq!(rig.count(|e| *e == GameEvent::Jumped), 1);
        assert_eq!(rig.count(|e| matches!(e, GameEvent::Landed { .. })), 1);
    }

    /// Peak height (px above the floor) of a jump with jump held `hold` ticks.
    fn peak(hold: usize) -> f32 {
        let mut rig = Rig::new(FLAT);
        let floor = rig.player.aabb().bottom();
        let mut best = 0.0_f32;
        for t in 0..200 {
            let input = Input {
                jump: t < hold,
                jump_pressed: t == 0,
                ..Input::default()
            };
            rig.step(input);
            best = best.max(floor - rig.player.aabb().bottom());
        }
        best
    }

    #[test]
    fn held_jump_goes_higher_than_tapped() {
        let full = peak(200);
        let tap = peak(1);
        let short = peak(10);
        assert!(full > 3.5 * TILE && full < 4.5 * TILE, "full jump {full}");
        assert!(tap < 1.5 * TILE, "tap {tap}");
        assert!(tap < short && short < full, "{tap} < {short} < {full}");
    }

    #[test]
    fn walls_stop_the_player() {
        let mut rig = Rig::new(
            "\
......
......
P..B..
######",
        );
        let right = Input {
            right: true,
            ..Input::default()
        };
        rig.steps(right, 120);
        assert_eq!(rig.player.aabb().right(), 3.0 * TILE);
        assert_eq!(rig.player.velocity().x, 0.0);
    }

    #[test]
    fn ceiling_stops_a_jump() {
        let mut rig = Rig::new(
            "\
.......
BBBBBBB
.......
.......
P......
#######",
        );
        rig.step(jump_press());
        let mut bumped_at = None;
        for t in 0..60 {
            rig.step(held());
            if rig.player.aabb().top() <= 2.0 * TILE + 0.001 {
                bumped_at = Some(t);
                break;
            }
        }
        assert!(bumped_at.is_some(), "reached the ceiling");
        assert!(rig.player.velocity().y >= 0.0, "upward motion stopped");
        rig.step(held());
        assert!(
            rig.player.aabb().top() >= 2.0 * TILE,
            "never inside the bricks"
        );
        rig.steps(held(), 120);
        assert!(rig.player.on_ground());
    }

    #[test]
    fn one_way_platform_jump_through_and_stand() {
        let mut rig = Rig::new(
            "\
......
......
......
.===..
......
.P....
######",
        );
        rig.step(jump_press());
        rig.steps(held(), 200);
        assert!(rig.player.on_ground());
        assert_eq!(rig.player.aabb().bottom(), 3.0 * TILE, "on the platform");
    }

    #[test]
    fn walking_off_a_ledge_is_not_a_jump() {
        let mut rig = Rig::new(LEDGE);
        let right = Input {
            right: true,
            ..Input::default()
        };
        rig.steps(right, 120);
        assert!(!rig.player.on_ground());
        assert_eq!(rig.count(|e| *e == GameEvent::Jumped), 0);
    }

    /// Walks right off the ledge, then waits `wait` airborne ticks and presses
    /// jump. Returns whether a jump happened.
    fn jump_after_leaving_ledge(wait: usize) -> bool {
        let mut rig = Rig::new(LEDGE);
        let right = Input {
            right: true,
            ..Input::default()
        };
        while rig.player.on_ground() {
            rig.step(right);
        }
        rig.steps(right, wait);
        rig.step(Input {
            jump: true,
            jump_pressed: true,
            right: true,
            ..Input::default()
        });
        rig.count(|e| *e == GameEvent::Jumped) == 1
    }

    #[test]
    fn coyote_jump_works_shortly_after_leaving_a_ledge_only() {
        assert!(jump_after_leaving_ledge(0));
        assert!(jump_after_leaving_ledge(6), "0.05 s after: still allowed");
        assert!(jump_after_leaving_ledge(COYOTE_TICKS as usize - 2));
        assert!(!jump_after_leaving_ledge(COYOTE_TICKS as usize + 2));
        assert!(!jump_after_leaving_ledge(40), "long gone");
    }

    /// Drops the player from a height, presses jump `early` ticks before the
    /// tick it lands, and reports whether it jumped again on landing.
    fn buffered_jump(early: usize) -> bool {
        // Find the landing tick first.
        let mut probe = Rig::new(FLAT);
        probe.drop_from(3.0 * TILE);
        let mut land_tick = 0;
        for t in 0..400 {
            probe.step(Input::default());
            if probe.player.on_ground() {
                land_tick = t;
                break;
            }
        }
        let mut rig = Rig::new(FLAT);
        rig.drop_from(3.0 * TILE);
        for t in 0..land_tick + 10 {
            let press = t + early == land_tick;
            rig.step(Input {
                jump: t + early >= land_tick,
                jump_pressed: press,
                ..Input::default()
            });
        }
        rig.count(|e| *e == GameEvent::Jumped) == 1
    }

    #[test]
    fn jump_buffer_fires_on_touchdown() {
        assert!(buffered_jump(0));
        assert!(buffered_jump(5));
        assert!(buffered_jump(JUMP_BUFFER_TICKS as usize - 2));
        assert!(!buffered_jump(JUMP_BUFFER_TICKS as usize + 4), "too early");
    }

    #[test]
    fn run_is_faster_than_walk_and_turnaround_is_quick() {
        let mut rig = Rig::new(FLAT);
        let walk = Input {
            right: true,
            ..Input::default()
        };
        rig.steps(walk, 60);
        assert_eq!(rig.player.velocity().x, WALK_SPEED);
        assert_eq!(rig.player.anim(), PlayerAnim::Walk);
        let run = Input {
            right: true,
            run: true,
            ..Input::default()
        };
        rig.steps(run, 60);
        assert_eq!(rig.player.velocity().x, RUN_SPEED);
        assert_eq!(rig.player.anim(), PlayerAnim::Run);
        // Reversing from full run takes far less time than reaching it.
        let back = Input {
            left: true,
            run: true,
            ..Input::default()
        };
        rig.step(back);
        assert_eq!(rig.player.anim(), PlayerAnim::Skid);
        assert_eq!(rig.player.facing(), Facing::Left);
        let mut ticks = 1;
        while rig.player.velocity().x > 0.0 {
            rig.step(back);
            ticks += 1;
        }
        let accel_ticks = (RUN_SPEED / (GROUND_ACCEL * TICK)).ceil() as usize;
        assert!(ticks * 2 < accel_ticks, "{ticks} vs {accel_ticks}");
    }

    #[test]
    fn letting_go_decelerates_to_a_stop() {
        let mut rig = Rig::new(FLAT);
        rig.steps(
            Input {
                right: true,
                ..Input::default()
            },
            60,
        );
        rig.steps(Input::default(), 60);
        assert_eq!(rig.player.velocity().x, 0.0);
        assert_eq!(rig.player.anim(), PlayerAnim::Idle);
    }

    #[test]
    fn hurt_knocks_back_and_stuns() {
        let mut rig = Rig::new(FLAT);
        rig.player.hurt(rig.player.center().x + 10.0);
        assert!(rig.player.is_invulnerable());
        assert!(rig.player.velocity().x < 0.0, "pushed away from the source");
        // Stunned: input ignored, no jump.
        rig.step(jump_press());
        assert_eq!(rig.count(|e| *e == GameEvent::Jumped), 0);
        assert_eq!(rig.player.anim(), PlayerAnim::Hurt);
        rig.steps(Input::default(), INVULN_TICKS as usize);
        assert!(!rig.player.is_invulnerable());
    }

    #[test]
    fn death_sequence_runs_its_length() {
        let mut rig = Rig::new(FLAT);
        rig.player.die(DeathCause::Hit);
        assert_eq!(rig.player.anim(), PlayerAnim::Dead);
        let y0 = rig.player.aabb().y;
        rig.steps(Input::default(), DEATH_FREEZE_TICKS as usize - 1);
        assert_eq!(rig.player.aabb().y, y0, "frozen first");
        rig.steps(Input::default(), 10);
        assert!(rig.player.aabb().y < y0, "then pops up");
        assert!(!rig.player.death_finished());
        rig.steps(Input::default(), DEATH_TICKS as usize);
        assert!(rig.player.death_finished());
        assert!(rig.events.is_empty(), "the player emits nothing once dead");
    }
}
