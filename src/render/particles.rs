//! Visual feedback: particles, score popups, screen shake, flashes and the
//! checkpoint flags' raise. Purely the frontend's state, driven by drained
//! [`GameEvent`]s and by reading the world; it never touches the
//! simulation. [`Feedback`] is pure and tested; [`draw`] paints it.

use macroquad::prelude::draw_rectangle;
use nicolo_bros::game::world::{BOSS_SCORE, CAT_SCORE, COIN_SCORE};
use nicolo_bros::game::{Facing, GameEvent, Player, PlayerAnim, World};

use super::camera::View;
use super::palette::{self, faded, Rgba};
use super::text::PixelFont;

/// Never more particles than this; the oldest give way.
pub const MAX_PARTICLES: usize = 600;

/// Dash streaks: pale rose and white, readable on any sky.
const DASH_COLOURS: [Rgba; 3] = [
    [255, 170, 204, 255],
    [255, 255, 255, 255],
    [222, 84, 140, 255],
];

/// The cat's magic smoke.
const SMOKE_COLOURS: [Rgba; 3] = [[92, 80, 130, 255], [150, 132, 190, 255], [46, 40, 64, 255]];

/// Running at least this fast raises dust, px/s.
const RUN_DUST: f32 = 280.0;

/// Seconds between a dash's afterimages.
const TRAIL_EVERY: f32 = 0.03;

/// The longest step [`Feedback::update`] takes, in seconds.
const MAX_DT: f32 = 0.1;

/// How long a checkpoint pennant takes to climb its pole, in seconds.
pub const RAISE_SECS: f32 = 0.6;

/// How a particle is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// A filled square (dust, confetti).
    Square,
    /// A small plus sign (sparkles).
    Sparkle,
}

/// One particle, in world pixels and seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    /// Downward acceleration, px/s².
    pub gravity: f32,
    /// Fraction of speed kept per second (1 = no drag).
    pub drag: f32,
    pub age: f32,
    pub life: f32,
    /// Side length in world pixels.
    pub size: f32,
    pub colour: Rgba,
    pub shape: Shape,
}

impl Particle {
    /// 1 when new, fading to 0 at the end of its life.
    pub fn alpha(&self) -> f32 {
        if self.life <= 0.0 {
            return 0.0;
        }
        (1.0 - self.age / self.life).clamp(0.0, 1.0)
    }
}

/// Floating text (stomp points, "CHECKPOINT!").
#[derive(Clone, Debug, PartialEq)]
pub struct Popup {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub colour: Rgba,
    pub age: f32,
    pub life: f32,
}

impl Popup {
    /// Fully visible for the first 60% of its life, then fades.
    pub fn alpha(&self) -> f32 {
        let t = self.age / self.life.max(f32::EPSILON);
        ((1.0 - t) / 0.4).clamp(0.0, 1.0)
    }
}

/// A full-screen tint that fades out.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Flash {
    colour: Rgba,
    strength: f32,
    left: f32,
    total: f32,
}

/// A small deterministic random source (xorshift), so effects look varied
/// but tests are repeatable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    /// Uniform in `lo..hi`.
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        let unit = (self.next() >> 8) as f32 / (1u32 << 24) as f32;
        lo + (hi - lo) * unit
    }
}

/// Everything the frontend draws that the simulation does not know about.
#[derive(Clone, Debug, PartialEq)]
pub struct Feedback {
    particles: Vec<Particle>,
    popups: Vec<Popup>,
    flash: Option<Flash>,
    shake_left: f32,
    shake_total: f32,
    shake_strength: f32,
    shake_offset: (f32, f32),
    /// Checkpoints being raised: (x of the base, seconds since reached).
    raises: Vec<(f32, f32)>,
    /// Seconds until the next puff of skid dust.
    dust_timer: [f32; 2],
    /// Seconds until the next afterimage of a dash.
    trail_timer: [f32; 2],
    rng: Rng,
}

impl Default for Feedback {
    fn default() -> Self {
        Self::new()
    }
}

impl Feedback {
    pub fn new() -> Self {
        Self {
            particles: Vec::new(),
            popups: Vec::new(),
            flash: None,
            shake_left: 0.0,
            shake_total: 0.0,
            shake_strength: 0.0,
            shake_offset: (0.0, 0.0),
            raises: Vec::new(),
            dust_timer: [0.0; 2],
            trail_timer: [0.0; 2],
            rng: Rng(0x9E37_79B9),
        }
    }

    /// Forgets everything (a new run).
    pub fn clear(&mut self) {
        let rng = self.rng;
        *self = Self::new();
        self.rng = rng;
    }

    pub fn particles(&self) -> &[Particle] {
        &self.particles
    }

    pub fn popups(&self) -> &[Popup] {
        &self.popups
    }

    /// How far to move the view this frame, in world pixels.
    pub fn shake_offset(&self) -> (f32, f32) {
        self.shake_offset
    }

    /// The flash colour and its opacity now, if one is showing.
    pub fn flash(&self) -> Option<(Rgba, f32)> {
        self.flash.map(|f| {
            let alpha = f.strength * (f.left / f.total.max(f32::EPSILON));
            (f.colour, alpha.clamp(0.0, 1.0))
        })
    }

    /// How far up its pole the pennant of the checkpoint at `base_x` is, 0
    /// to 1. A checkpoint with no raise in progress is all the way up.
    pub fn raise_progress(&self, base_x: f32) -> f32 {
        self.raises
            .iter()
            .find(|(x, _)| (x - base_x).abs() < 1.0)
            .map_or(1.0, |(_, age)| (age / RAISE_SECS).clamp(0.0, 1.0))
    }

    /// Reacts to one frame's events. `world` is the world after the frame's
    /// steps (for the player's position); `stomp_points` is what the frame's
    /// stomps scored (see [`stomp_points`]).
    pub fn on_events(&mut self, events: &[GameEvent], world: Option<&World>, stomp_points: u32) {
        let mut feet = world.map(|w| w.player().feet());
        let last_stomp = events
            .iter()
            .rposition(|e| matches!(e, GameEvent::EnemyStomped { .. }));
        for (i, event) in events.iter().enumerate() {
            match *event {
                GameEvent::DashStarted { x, y, facing_right } => {
                    self.dash_burst(x, y, facing_right)
                }
                GameEvent::DashEnded { x, y } => self.dash_puff(x, y),
                GameEvent::CatSent { x, y } => self.dust(x, y + 8.0, 4, 70.0),
                GameEvent::CatStruck { x, y } => {
                    self.burst(x, y, 8, 170.0, &[palette::TEXT, SMOKE_COLOURS[1]]);
                    self.popup(x, y - 10.0, CAT_SCORE.to_string(), [206, 255, 92, 255]);
                }
                GameEvent::CatPuffed { x, y } => self.smoke(x, y),
                GameEvent::CatIdle { x, y } => {
                    // One at a time, however fast the key is hit.
                    self.popups.retain(|p| p.text != "?");
                    self.popup(x, y - 20.0, "?".to_owned(), palette::TEXT);
                }
                GameEvent::SecondPlayer(acts) => {
                    let hero =
                        world.and_then(|w| if acts { w.partner() } else { Some(w.player()) });
                    feet = hero.map(|hero| hero.feet());
                }
                GameEvent::Jumped => {
                    if let Some(f) = feet {
                        self.dust(f.x, f.y, 4, 60.0);
                    }
                }
                GameEvent::Rebounded { x, y } => self.dust(x, y, 6, 90.0),
                GameEvent::Bounced { x, y } => self.dust(x, y, 10, 140.0),
                GameEvent::SlamStarted { x, y } => self.dust(x, y, 4, 60.0),
                GameEvent::HeroSwitched { x, y } => {
                    self.burst(x, y, 8, 160.0, &[palette::TEXT, palette::TEXT_GOLD])
                }
                GameEvent::BetPlayed { x, y, won, coins } => {
                    let (sign, colour) = if won {
                        ('+', palette::TEXT_GOLD)
                    } else {
                        ('-', palette::TEXT_WARN)
                    };
                    self.popup(x, y - 40.0, format!("{sign}{coins}"), colour);
                    self.dust(x, y, 8, 120.0);
                }
                GameEvent::BetRefused { x, y } => {
                    self.popup(x, y - 40.0, "NOT ENOUGH".to_owned(), palette::TEXT_DIM)
                }
                // Heard; what it changes shows by itself.
                GameEvent::Shaken | GameEvent::ShakeRefused | GameEvent::NemesisMet => {}
                GameEvent::GateMoved { x, y, .. }
                | GameEvent::ZoneObserved { x, y }
                | GameEvent::ZoneAnchored { x, y } => self.dust(x, y, 8, 120.0),
                GameEvent::HelperJoined { x, y } => self.dust(x, y, 8, 90.0),
                GameEvent::BlockBroken { x, y } => {
                    self.burst(x, y, 14, 220.0, &SMOKE_COLOURS);
                    self.shake(0.12, 2.0);
                }
                GameEvent::Sprung { x, y } | GameEvent::Launched { x, y } => {
                    self.burst(x, y, 8, 200.0, &[palette::TEXT, palette::TEXT_GOLD])
                }
                GameEvent::Landed { speed } => {
                    if let Some(f) = feet {
                        if speed > 260.0 {
                            let count = 3 + ((speed - 260.0) / 90.0) as usize;
                            self.dust(f.x, f.y, count.min(10), 40.0 + speed * 0.12);
                        }
                    }
                    if speed > 780.0 {
                        self.shake(0.12, 2.0);
                    }
                }
                GameEvent::CoinCollected { x, y } => {
                    let gold = [
                        palette::TEXT_GOLD,
                        [255, 180, 40, 255],
                        [255, 246, 170, 255],
                    ];
                    self.burst_sized(x, y, 8, 130.0, &gold, 3.0);
                }
                GameEvent::EnemyStomped { x, y } => {
                    self.burst(x, y, 7, 150.0, &[palette::TEXT, [196, 202, 219, 255]]);
                    if Some(i) == last_stomp && stomp_points > 0 {
                        self.popup(x, y - 10.0, stomp_points.to_string(), palette::TEXT);
                    }
                }
                GameEvent::PlayerHurt => {
                    self.shake(0.3, 4.0);
                    self.set_flash([255, 60, 80, 255], 0.35, 0.25);
                    if let Some(f) = feet {
                        self.burst(f.x, f.y - 16.0, 6, 120.0, &[[255, 110, 110, 255]]);
                    }
                }
                GameEvent::PlayerDied => {
                    self.shake(0.35, 5.0);
                    self.set_flash([255, 255, 255, 255], 0.45, 0.3);
                }
                GameEvent::CheckpointReached { x, y } => {
                    self.raises.retain(|(rx, _)| (rx - x).abs() >= 1.0);
                    self.raises.push((x, 0.0));
                    self.burst(
                        x,
                        y - 64.0,
                        14,
                        170.0,
                        &[palette::TEXT_GOLD, [255, 148, 62, 255], palette::TEXT],
                    );
                    self.popup(x, y - 80.0, "CHECKPOINT!".to_owned(), palette::TEXT_GOLD);
                }
                GameEvent::LevelComplete => {
                    if let Some(f) = feet {
                        self.confetti(f.x, f.y - 40.0);
                    }
                    self.set_flash([255, 240, 180, 255], 0.4, 0.4);
                }
                GameEvent::BossWoke { .. } => self.shake(0.5, 4.0),
                GameEvent::BossHit { x, y } => {
                    self.shake(0.25, 5.0);
                    self.burst(x, y, 16, 240.0, &[palette::TEXT, palette::TEXT_GOLD]);
                }
                GameEvent::BossDefeated { x, y } => {
                    self.shake(0.7, 7.0);
                    self.set_flash([255, 255, 255, 255], 0.5, 0.4);
                    self.confetti(x, y);
                    self.popup(x, y - 40.0, BOSS_SCORE.to_string(), palette::TEXT_GOLD);
                }
                // Shown by the map itself.
                GameEvent::MapMoved | GameEvent::PathOpened | GameEvent::GameOver => {}
            }
        }
    }

    /// Dust while the player skids, read from the world every frame.
    pub fn ambient(&mut self, world: &World, dt: f32) {
        for (i, hero) in world.played().enumerate() {
            self.follow(i, hero, dt);
        }
    }

    /// What the feet of player `i` raise.
    fn follow(&mut self, i: usize, player: &Player, dt: f32) {
        if player.anim() == PlayerAnim::Skid && player.on_ground() {
            self.dust_timer[i] -= dt;
            if self.dust_timer[i] <= 0.0 {
                self.dust_timer[i] = 0.06;
                let f = player.feet();
                let back = -player.velocity().x.signum() * 6.0;
                self.dust(f.x + back, f.y, 1, 50.0);
            }
        } else if player.on_ground() && player.velocity().x.abs() > RUN_DUST {
            // A puff at each stride of a full run.
            self.dust_timer[i] -= dt;
            if self.dust_timer[i] <= 0.0 {
                self.dust_timer[i] = 0.15;
                let f = player.feet();
                self.dust(f.x - player.velocity().x.signum() * 10.0, f.y, 2, 36.0);
            }
        } else {
            self.dust_timer[i] = 0.0;
        }
        if player.is_dashing() {
            self.trail_timer[i] -= dt;
            if self.trail_timer[i] <= 0.0 {
                self.trail_timer[i] = TRAIL_EVERY;
                let c = player.center();
                self.dash_trail(c.x, c.y, player.facing() == Facing::Right);
            }
        } else {
            self.trail_timer[i] = 0.0;
        }
    }

    /// Advances everything by `dt` seconds (capped) and drops what is spent.
    pub fn update(&mut self, dt: f32) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, MAX_DT)
        } else {
            0.0
        };
        for p in &mut self.particles {
            p.vy += p.gravity * dt;
            let keep = p.drag.clamp(0.0, 1.0).powf(dt);
            p.vx *= keep;
            p.vy *= keep;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.age += dt;
        }
        self.particles.retain(|p| p.age < p.life);
        for popup in &mut self.popups {
            popup.y -= 36.0 * dt;
            popup.age += dt;
        }
        self.popups.retain(|p| p.age < p.life);
        if let Some(flash) = &mut self.flash {
            flash.left -= dt;
        }
        if self.flash.is_some_and(|f| f.left <= 0.0) {
            self.flash = None;
        }
        for raise in &mut self.raises {
            raise.1 += dt;
        }
        self.raises.retain(|(_, age)| *age < RAISE_SECS);
        self.shake_left = (self.shake_left - dt).max(0.0);
        self.shake_offset = if self.shake_left > 0.0 {
            let amount = self.shake_strength * self.shake_left / self.shake_total.max(f32::EPSILON);
            (
                self.rng.range(-amount, amount).round(),
                self.rng.range(-amount, amount).round(),
            )
        } else {
            (0.0, 0.0)
        };
    }

    fn push(&mut self, particle: Particle) {
        if self.particles.len() >= MAX_PARTICLES {
            self.particles.remove(0);
        }
        self.particles.push(particle);
    }

    fn dust(&mut self, x: f32, y: f32, count: usize, speed: f32) {
        for _ in 0..count {
            let vx = self.rng.range(-speed, speed);
            let vy = self.rng.range(-speed * 0.6, -speed * 0.1);
            let life = self.rng.range(0.25, 0.45);
            let size = if self.rng.range(0.0, 1.0) < 0.5 {
                4.0
            } else {
                2.0
            };
            let jitter = self.rng.range(-6.0, 6.0);
            self.push(Particle {
                x: x + jitter,
                y: y - 2.0,
                vx,
                vy,
                gravity: 120.0,
                drag: 0.05,
                age: 0.0,
                life,
                size,
                colour: [236, 226, 206, 255],
                shape: Shape::Square,
            });
        }
    }

    /// Streaks thrown back from the player as a dash starts.
    fn dash_burst(&mut self, x: f32, y: f32, facing_right: bool) {
        let back = if facing_right { -1.0 } else { 1.0 };
        for i in 0..6 {
            let row = (i as f32 - 2.5) * 5.0;
            let speed = self.rng.range(120.0, 220.0);
            let life = self.rng.range(0.12, 0.2);
            self.push(Particle {
                x: x + back * 8.0,
                y: y + row,
                vx: back * speed,
                vy: 0.0,
                gravity: 0.0,
                drag: 0.02,
                age: 0.0,
                life,
                size: 4.0,
                colour: DASH_COLOURS[i % DASH_COLOURS.len()],
                shape: Shape::Square,
            });
        }
    }

    /// One afterimage: two squares that hang where the player was.
    fn dash_trail(&mut self, x: f32, y: f32, facing_right: bool) {
        let back = if facing_right { -1.0 } else { 1.0 };
        for (dy, colour) in [(-8.0, DASH_COLOURS[0]), (8.0, DASH_COLOURS[1])] {
            let jitter = self.rng.range(-3.0, 3.0);
            self.push(Particle {
                x: x + back * 6.0,
                y: y + dy + jitter,
                vx: back * 20.0,
                vy: 0.0,
                gravity: 0.0,
                drag: 0.1,
                age: 0.0,
                life: 0.16,
                size: 4.0,
                colour,
                shape: Shape::Square,
            });
        }
    }

    /// A rising violet cloud where the cat vanishes or appears.
    fn smoke(&mut self, x: f32, y: f32) {
        for i in 0..12 {
            let vx = self.rng.range(-50.0, 50.0);
            let vy = self.rng.range(-70.0, 10.0);
            let (dx, dy) = (self.rng.range(-8.0, 8.0), self.rng.range(-8.0, 8.0));
            let life = self.rng.range(0.3, 0.6);
            self.push(Particle {
                x: x + dx,
                y: y + dy,
                vx,
                vy,
                gravity: -60.0,
                drag: 0.1,
                age: 0.0,
                life,
                size: if i % 3 == 0 { 6.0 } else { 4.0 },
                colour: SMOKE_COLOURS[i % SMOKE_COLOURS.len()],
                shape: Shape::Square,
            });
        }
    }

    /// A small puff where a dash ran out.
    fn dash_puff(&mut self, x: f32, y: f32) {
        self.burst(x, y, 5, 70.0, &DASH_COLOURS);
    }

    fn burst(&mut self, x: f32, y: f32, count: usize, speed: f32, colours: &[Rgba]) {
        self.burst_sized(x, y, count, speed, colours, 2.0);
    }

    fn burst_sized(
        &mut self,
        x: f32,
        y: f32,
        count: usize,
        speed: f32,
        colours: &[Rgba],
        size: f32,
    ) {
        for i in 0..count {
            let angle =
                std::f32::consts::TAU * (i as f32 + self.rng.range(0.0, 0.6)) / count as f32;
            let v = speed * self.rng.range(0.6, 1.0);
            let colour = colours
                .get(i % colours.len().max(1))
                .copied()
                .unwrap_or(palette::TEXT);
            let life = self.rng.range(0.35, 0.6);
            self.push(Particle {
                x,
                y,
                vx: angle.cos() * v,
                vy: angle.sin() * v,
                gravity: 200.0,
                drag: 0.1,
                age: 0.0,
                life,
                size,
                colour,
                shape: Shape::Sparkle,
            });
        }
    }

    fn confetti(&mut self, x: f32, y: f32) {
        const COLOURS: [Rgba; 5] = [
            [255, 214, 64, 255],
            [56, 183, 168, 255],
            [255, 148, 62, 255],
            [150, 78, 200, 255],
            [240, 66, 96, 255],
        ];
        for i in 0..60 {
            let vx = self.rng.range(-260.0, 260.0);
            let vy = self.rng.range(-520.0, -180.0);
            let jitter = self.rng.range(-10.0, 10.0);
            let life = self.rng.range(1.4, 2.4);
            self.push(Particle {
                x: x + jitter,
                y,
                vx,
                vy,
                gravity: 520.0,
                drag: 0.3,
                age: 0.0,
                life,
                size: 4.0,
                colour: COLOURS[i % COLOURS.len()],
                shape: Shape::Square,
            });
        }
    }

    fn popup(&mut self, x: f32, y: f32, text: String, colour: Rgba) {
        self.popups.push(Popup {
            x,
            y,
            text,
            colour,
            age: 0.0,
            life: 1.0,
        });
    }

    fn shake(&mut self, secs: f32, strength: f32) {
        if strength >= self.shake_strength || self.shake_left <= 0.0 {
            self.shake_strength = strength;
        }
        self.shake_left = self.shake_left.max(secs);
        self.shake_total = self.shake_left;
    }

    fn set_flash(&mut self, colour: Rgba, strength: f32, secs: f32) {
        self.flash = Some(Flash {
            colour,
            strength,
            left: secs,
            total: secs,
        });
    }
}

/// What a frame's stomps scored: the frame's score change less what its
/// coins, its cat kills, a boss and any time bonus account for (the score moves for
/// nothing else).
pub fn stomp_points(score_delta: u32, events: &[GameEvent], time_bonus: u32) -> u32 {
    let coins = events
        .iter()
        .filter(|e| matches!(e, GameEvent::CoinCollected { .. }))
        .count() as u32;
    let cat = events
        .iter()
        .filter(|e| matches!(e, GameEvent::CatStruck { .. }))
        .count() as u32;
    let boss = events
        .iter()
        .filter(|e| matches!(e, GameEvent::BossDefeated { .. }))
        .count() as u32;
    let completed = events.iter().any(|e| matches!(e, GameEvent::LevelComplete));
    let bonus = if completed { time_bonus } else { 0 };
    score_delta
        .saturating_sub(coins.saturating_mul(COIN_SCORE))
        .saturating_sub(cat.saturating_mul(CAT_SCORE))
        .saturating_sub(boss.saturating_mul(BOSS_SCORE))
        .saturating_sub(bonus)
}

/// Paints the particles and popups in the world, then the flash over the
/// whole screen if `flashes`.
pub fn draw(feedback: &Feedback, view: &View, font: &PixelFont, flashes: bool) {
    for p in feedback.particles() {
        let (x, y) = view.to_screen(p.x, p.y);
        let s = view.scale(p.size).max(1.0);
        let colour = faded(p.colour, p.alpha());
        match p.shape {
            Shape::Square => draw_rectangle(x - s * 0.5, y - s * 0.5, s, s, colour),
            Shape::Sparkle => {
                draw_rectangle(x - s * 1.5, y - s * 0.5, s * 3.0, s, colour);
                draw_rectangle(x - s * 0.5, y - s * 1.5, s, s * 3.0, colour);
            }
        }
    }
    let px = (view.zoom * 1.5).round().max(1.0);
    for popup in feedback.popups() {
        let (x, y) = view.to_screen(popup.x, popup.y);
        font.draw_centered_shadowed(&popup.text, x, y, px, popup.colour, popup.alpha());
    }
    if let Some((colour, alpha)) = feedback.flash().filter(|_| flashes) {
        draw_rectangle(0.0, 0.0, view.screen_w, view.screen_h, faded(colour, alpha));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nicolo_bros::game::{Character, Game, Input, Pad, Party};

    fn playing_world() -> Game {
        let mut game = Game::new();
        game.step(&Input {
            start_pressed: true,
            ..Input::default()
        });
        game
    }

    #[test]
    fn particles_die_at_the_end_of_their_life() {
        let mut fx = Feedback::new();
        fx.on_events(&[GameEvent::CoinCollected { x: 100.0, y: 100.0 }], None, 0);
        assert_eq!(fx.particles().len(), 8);
        let longest = fx.particles().iter().map(|p| p.life).fold(0.0, f32::max);
        assert!(longest <= 0.6);
        let mut t = 0.0;
        while t < longest - 0.05 {
            fx.update(0.05);
            t += 0.05;
        }
        assert!(
            !fx.particles().is_empty(),
            "the longest-lived is still there"
        );
        fx.update(0.1);
        assert!(fx.particles().is_empty(), "all gone after their lives");
    }

    #[test]
    fn a_dash_bursts_streaks_backwards_then_puffs_and_all_die_young() {
        let mut fx = Feedback::new();
        fx.on_events(
            &[GameEvent::DashStarted {
                x: 100.0,
                y: 50.0,
                facing_right: true,
            }],
            None,
            0,
        );
        assert!(!fx.particles().is_empty());
        assert!(fx.particles().iter().all(|p| p.vx < 0.0 && p.life <= 0.2));
        fx.clear();
        fx.dash_trail(100.0, 50.0, false);
        assert!(fx.particles().iter().all(|p| p.vx > 0.0 && p.life <= 0.2));
        fx.clear();
        fx.on_events(&[GameEvent::DashEnded { x: 100.0, y: 50.0 }], None, 0);
        assert!(!fx.particles().is_empty());
        for _ in 0..7 {
            fx.update(0.1);
        }
        assert!(fx.particles().is_empty(), "gone within 0.7 s");
    }

    #[test]
    fn alpha_fades_from_one_to_zero() {
        let mut p = Particle {
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            gravity: 0.0,
            drag: 1.0,
            age: 0.0,
            life: 2.0,
            size: 1.0,
            colour: [0; 4],
            shape: Shape::Square,
        };
        assert_eq!(p.alpha(), 1.0);
        p.age = 1.0;
        assert_eq!(p.alpha(), 0.5);
        p.age = 3.0;
        assert_eq!(p.alpha(), 0.0);
    }

    #[test]
    fn particles_move_and_fall() {
        let mut fx = Feedback::new();
        fx.on_events(&[GameEvent::EnemyStomped { x: 0.0, y: 0.0 }], None, 0);
        let before: Vec<Particle> = fx.particles().to_vec();
        fx.update(0.1);
        for (a, b) in before.iter().zip(fx.particles()) {
            assert!((b.x, b.y) != (a.x, a.y), "it moved");
            assert!(b.age > a.age, "it aged");
        }
        // A resting particle with no drag falls under its gravity.
        let mut fx = Feedback::new();
        fx.push(Particle {
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            gravity: 100.0,
            drag: 1.0,
            age: 0.0,
            life: 1.0,
            size: 1.0,
            colour: [0; 4],
            shape: Shape::Square,
        });
        fx.update(0.1);
        assert!(fx.particles()[0].vy > 9.9 && fx.particles()[0].y > 0.0);
    }

    #[test]
    fn the_particle_count_is_capped() {
        let mut fx = Feedback::new();
        let coins: Vec<GameEvent> = (0..200)
            .map(|i| GameEvent::CoinCollected {
                x: i as f32,
                y: 0.0,
            })
            .collect();
        fx.on_events(&coins, None, 0);
        assert_eq!(fx.particles().len(), MAX_PARTICLES);
    }

    #[test]
    fn one_popup_per_frame_of_stomps_on_the_last_one() {
        let mut fx = Feedback::new();
        let events = [
            GameEvent::EnemyStomped { x: 10.0, y: 50.0 },
            GameEvent::EnemyStomped { x: 90.0, y: 50.0 },
        ];
        fx.on_events(&events, None, 300);
        assert_eq!(fx.popups().len(), 1);
        assert_eq!(fx.popups()[0].text, "300");
        assert_eq!(fx.popups()[0].x, 90.0);
        let before = fx.popups()[0].y;
        fx.update(0.05);
        assert!(fx.popups()[0].y < before, "popups rise");
        for _ in 0..20 {
            fx.update(0.05);
        }
        assert!(fx.popups().is_empty(), "and expire after a second");
    }

    #[test]
    fn a_cat_kill_shows_its_own_points_and_not_as_a_stomp() {
        let events = [
            GameEvent::CatStruck { x: 1.0, y: 2.0 },
            GameEvent::EnemyStomped { x: 3.0, y: 4.0 },
        ];
        let stomps = stomp_points(CAT_SCORE + 400, &events, 0);
        assert_eq!(stomps, 400);
        let mut fb = Feedback::new();
        fb.on_events(&events, None, stomps);
        let texts: Vec<&str> = fb.popups().iter().map(|p| p.text.as_str()).collect();
        assert_eq!(texts, ["100", "400"]);
    }

    #[test]
    fn hammering_a_useless_call_shows_one_question_mark() {
        let mut fb = Feedback::new();
        for _ in 0..5 {
            fb.on_events(&[GameEvent::CatIdle { x: 0.0, y: 0.0 }], None, 0);
        }
        assert_eq!(fb.popups().len(), 1);
    }

    #[test]
    fn stomp_points_subtract_coins_and_bonus() {
        let stomp = GameEvent::EnemyStomped { x: 0.0, y: 0.0 };
        let coin = GameEvent::CoinCollected { x: 0.0, y: 0.0 };
        assert_eq!(stomp_points(100, &[stomp], 0), 100);
        assert_eq!(stomp_points(250, &[stomp, coin], 0), 200);
        assert_eq!(stomp_points(50, &[coin], 0), 0);
        assert_eq!(
            stomp_points(1100, &[stomp, GameEvent::LevelComplete], 1000),
            100
        );
        assert_eq!(stomp_points(0, &[coin, coin], 0), 0, "never underflows");
    }

    #[test]
    fn hurt_shakes_and_flashes_then_settles() {
        let mut fx = Feedback::new();
        fx.on_events(&[GameEvent::PlayerHurt], None, 0);
        assert!(fx.flash().is_some());
        let mut moved = false;
        for _ in 0..10 {
            fx.update(0.01);
            moved |= fx.shake_offset() != (0.0, 0.0);
        }
        assert!(moved, "the view shook");
        for _ in 0..10 {
            fx.update(0.05);
        }
        assert_eq!(fx.shake_offset(), (0.0, 0.0));
        assert!(fx.flash().is_none());
    }

    #[test]
    fn a_reached_checkpoint_raises_its_pennant_over_time() {
        let mut fx = Feedback::new();
        assert_eq!(fx.raise_progress(500.0), 1.0, "unknown: already up");
        fx.on_events(
            &[GameEvent::CheckpointReached { x: 500.0, y: 512.0 }],
            None,
            0,
        );
        assert_eq!(fx.raise_progress(500.0), 0.0);
        for _ in 0..6 {
            fx.update(RAISE_SECS / 12.0);
        }
        let half = fx.raise_progress(500.0);
        assert!(half > 0.45 && half < 0.55, "{half}");
        for _ in 0..12 {
            fx.update(RAISE_SECS / 12.0);
        }
        assert_eq!(fx.raise_progress(500.0), 1.0);
        assert_eq!(fx.popups()[0].text, "CHECKPOINT!");
    }

    #[test]
    fn landing_dust_needs_a_real_fall() {
        let game = playing_world();
        let world = game.world();
        let mut fx = Feedback::new();
        fx.on_events(&[GameEvent::Landed { speed: 100.0 }], world, 0);
        assert!(fx.particles().is_empty(), "a hop raises no dust");
        fx.on_events(&[GameEvent::Landed { speed: 900.0 }], world, 0);
        assert!(fx.particles().len() >= 5);
        let feet = world.map(|w| w.player().feet()).expect("playing");
        assert!(fx.particles().iter().all(|p| (p.x - feet.x).abs() < 8.0));
    }

    #[test]
    fn clear_forgets_everything() {
        let mut fx = Feedback::new();
        fx.on_events(
            &[
                GameEvent::PlayerHurt,
                GameEvent::CoinCollected { x: 0.0, y: 0.0 },
            ],
            None,
            0,
        );
        fx.clear();
        assert!(fx.particles().is_empty() && fx.flash().is_none());
    }

    #[test]
    fn bad_time_steps_change_nothing() {
        let mut fx = Feedback::new();
        fx.on_events(&[GameEvent::CoinCollected { x: 0.0, y: 0.0 }], None, 0);
        let before = fx.clone();
        fx.update(f32::NAN);
        fx.update(-1.0);
        assert_eq!(fx.particles(), before.particles());
    }

    #[test]
    fn a_jump_raises_dust_where_its_player_is() {
        let mut game = Game::new();
        game.set_party(Party::two_players(Character::Nico));
        let start = Input {
            start_pressed: true,
            ..Input::default()
        };
        game.step(&start);
        let right = Pad {
            right: true,
            ..Pad::NONE
        };
        for _ in 0..120 {
            game.step(&Input {
                second: right,
                ..Input::default()
            });
        }
        game.drain_events();
        let jump = Pad {
            jump: true,
            jump_pressed: true,
            ..right
        };
        game.step(&Input {
            second: jump,
            ..Input::default()
        });
        let events = game.drain_events();
        assert!(events.contains(&GameEvent::Jumped));
        let world = game.world().unwrap();
        let (one, two) = (world.player().feet(), world.partner().unwrap().feet());
        assert!(two.x - one.x > 100.0);
        let mut fx = Feedback::new();
        fx.on_events(&events, Some(world), 0);
        assert!(!fx.particles().is_empty());
        assert!(fx.particles().iter().all(|p| (p.x - two.x).abs() < 32.0));
    }

    #[test]
    fn a_second_players_run_raises_dust() {
        let level = format!(
            "{}\nP{}\n{}",
            ".".repeat(60),
            ".".repeat(59),
            "#".repeat(60)
        );
        let mut game = Game::with_level(nicolo_bros::game::Level::parse(&level).unwrap());
        game.set_party(Party::two_players(Character::Nico));
        game.step(&Input {
            start_pressed: true,
            ..Input::default()
        });
        for _ in 0..120 {
            game.step(&Input {
                second: Pad {
                    right: true,
                    run: true,
                    ..Pad::NONE
                },
                ..Input::default()
            });
        }
        let mut fx = Feedback::new();
        fx.ambient(game.world().unwrap(), 1.0 / 60.0);
        assert!(!fx.particles().is_empty());
    }
}
