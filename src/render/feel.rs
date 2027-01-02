//! The weight of things: time that catches on an impact and stretches on a
//! great moment, a hero who squashes and stretches, the images left behind at
//! speed, the shock waves, the coins that fly to the counter.
//!
//! Purely the frontend's, like [`super::particles`]. It never changes what a
//! simulation step does, only how soon the next one comes: [`Feel::pace`]
//! scales the time the frame loop hands to the fixed steps.

use nicolo_bros::game::{Character, Facing, GameEvent, Player, PlayerAnim, World};
use nicolo_bros::mood::Mood;

use super::camera::View;
use super::stage::{Ring, MAX_WAVES};

/// Time during an impact: not quite still.
const FREEZE_PACE: f32 = 0.05;
/// The longest step [`Feel::update`] takes.
const MAX_DT: f32 = 0.1;
/// Seconds an image of the hero stays behind.
const GHOST_SECS: f32 = 0.28;
/// Seconds between two of them, in a dash and on a streak.
const DASH_EVERY: f32 = 0.035;
const STREAK_EVERY: f32 = 0.07;
/// A streak at least this strong leaves images at a run.
const STREAK_GHOSTS: f32 = 0.6;
/// Seconds a coin takes to reach the counter.
pub const FLIGHT_SECS: f32 = 0.5;
/// Coins in flight at once; more would be noise.
const MAX_FLIGHTS: usize = 12;
/// The hero's spring: how stiff, how damped, how far it goes.
const STIFFNESS: f32 = 420.0;
const DAMPING: f32 = 17.0;
const MAX_STRETCH: f32 = 0.3;

/// An image of the hero left behind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ghost {
    /// The hero's feet.
    pub x: f32,
    pub y: f32,
    pub character: Character,
    pub facing: Facing,
    pub anim: PlayerAnim,
    pub tick: u64,
    /// Left by a dash; otherwise by a streak.
    pub dash: bool,
    age: f32,
}

impl Ghost {
    /// 1 when left, 0 when gone.
    pub fn alpha(&self) -> f32 {
        (1.0 - self.age / GHOST_SECS).clamp(0.0, 1.0)
    }
}

/// A shock wave, in world pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wave {
    x: f32,
    y: f32,
    age: f32,
    life: f32,
    reach: f32,
    push: f32,
}

/// A coin on its way to the counter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    /// Where it was, in world pixels.
    pub x: f32,
    pub y: f32,
    age: f32,
}

impl Flight {
    /// How far it has got, 0 to 1, slow then fast.
    pub fn progress(&self) -> f32 {
        let t = (self.age / FLIGHT_SECS).clamp(0.0, 1.0);
        t * t
    }
}

/// See the module documentation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feel {
    /// Seconds of freeze left.
    freeze: f32,
    /// Slow motion: seconds left, out of how many, and how slow it began.
    slow_left: f32,
    slow_total: f32,
    slow_pace: f32,
    /// The hero's stretch (+ tall, - flat) and its speed.
    stretch: f32,
    stretch_speed: f32,
    ghosts: Vec<Ghost>,
    ghost_timer: f32,
    waves: Vec<Wave>,
    flights: Vec<Flight>,
    /// 1 as a coin reaches the counter.
    bump: f32,
}

impl Feel {
    pub fn new() -> Self {
        Self::default()
    }

    /// Forgets everything (a new run).
    pub fn clear(&mut self) {
        *self = Self::new();
    }

    /// How fast time goes this frame: 1, less in slow motion, almost 0 in an
    /// impact.
    pub fn pace(&self) -> f32 {
        if self.freeze > 0.0 {
            return FREEZE_PACE;
        }
        if self.slow_left > 0.0 {
            // Back to speed gently.
            let t = 1.0 - self.slow_left / self.slow_total.max(f32::EPSILON);
            return self.slow_pace + (1.0 - self.slow_pace) * t * t;
        }
        1.0
    }

    /// How much wider and taller than itself the hero is drawn.
    pub fn hero_scale(&self) -> (f32, f32) {
        (1.0 - self.stretch * 0.7, 1.0 + self.stretch)
    }

    pub fn ghosts(&self) -> &[Ghost] {
        &self.ghosts
    }

    pub fn flights(&self) -> &[Flight] {
        &self.flights
    }

    /// 1 as a coin reaches the counter, then back to 0.
    pub fn bump(&self) -> f32 {
        self.bump
    }

    /// The shock waves as `view` sees them.
    pub fn rings(&self, view: &View) -> Vec<Ring> {
        self.waves
            .iter()
            .map(|wave| {
                let t = (wave.age / wave.life).clamp(0.0, 1.0);
                let (x, y) = view.to_screen(wave.x, wave.y);
                Ring {
                    x,
                    y,
                    radius: view.scale(wave.reach * (1.0 - (1.0 - t) * (1.0 - t))),
                    push: view.scale(wave.push * (1.0 - t)),
                }
            })
            .collect()
    }

    /// Reacts to one frame's events. `world` is the world after them.
    pub fn on_events(&mut self, events: &[GameEvent], world: &World) {
        let mut feet = world.player().feet();
        // The second player's hero is drawn without a stretch.
        let mut aside = 0.0;
        for event in events {
            match *event {
                GameEvent::SecondPlayer(acts) => {
                    std::mem::swap(&mut aside, &mut self.stretch_speed);
                    let other = world.partner().filter(|_| acts);
                    feet = other.unwrap_or(world.player()).feet();
                }
                // The stretch is the other hero's.
                GameEvent::HeroSwitched { .. } => (self.stretch, self.stretch_speed) = (0.0, 0.0),
                GameEvent::Jumped | GameEvent::Rebounded { .. } => self.kick(3.6),
                GameEvent::Bounced { x, y } => {
                    self.kick(5.0);
                    self.wave(x, y, 0.3, 90.0, 5.0);
                }
                GameEvent::SlamStarted { .. } => self.kick(5.0),
                GameEvent::BlockBroken { .. } => self.freeze(0.03),
                // No stretch: it may not be the played hero.
                GameEvent::Launched { x, y } => self.wave(x, y, 0.3, 90.0, 5.0),
                GameEvent::Sprung { x, y } => {
                    self.kick(6.0);
                    self.wave(x, y, 0.3, 90.0, 5.0);
                }
                GameEvent::Landed { speed } => {
                    self.kick(-(speed / 900.0).clamp(0.0, 1.0) * 6.0);
                    if speed > 780.0 {
                        self.wave(feet.x, feet.y, 0.3, 90.0, 5.0);
                    }
                }
                GameEvent::CoinCollected { x, y } => {
                    if self.flights.len() < MAX_FLIGHTS {
                        self.flights.push(Flight { x, y, age: 0.0 });
                    }
                }
                GameEvent::EnemyStomped { x, y } => {
                    self.freeze(0.05);
                    self.kick(4.5);
                    self.wave(x, y, 0.35, 110.0, 7.0);
                }
                GameEvent::CatStruck { x, y } => {
                    self.freeze(0.03);
                    self.wave(x, y, 0.3, 80.0, 5.0);
                }
                GameEvent::DashStarted { x, y, .. } => self.wave(x, y, 0.25, 70.0, 4.0),
                GameEvent::CheckpointReached { x, y } => self.wave(x, y - 48.0, 0.7, 260.0, 5.0),
                GameEvent::PlayerHurt => {
                    self.freeze(0.09);
                    self.kick(-4.0);
                    self.wave(feet.x, feet.y - 16.0, 0.4, 150.0, 9.0);
                }
                GameEvent::PlayerDied => {
                    self.freeze(0.12);
                    self.slow(0.5, 0.7);
                }
                GameEvent::BossWoke { x, y } => {
                    self.slow(0.5, 0.7);
                    self.wave(x, y, 0.9, 420.0, 9.0);
                }
                GameEvent::BossHit { x, y } => {
                    self.freeze(0.1);
                    self.kick(4.5);
                    self.wave(x, y, 0.5, 260.0, 14.0);
                }
                GameEvent::BossDefeated { x, y } => {
                    self.freeze(0.16);
                    self.slow(0.25, 1.6);
                    self.wave(x, y, 1.1, 620.0, 22.0);
                }
                _ => {}
            }
        }
    }

    /// Leaves images behind a dash, or a run on a good streak. `dt` is the
    /// game's time.
    pub fn trail(&mut self, world: &World, mood: &Mood, dt: f32) {
        // Of two players, whoever dashes, or else the faster.
        let haste = |hero: &&Player| (hero.is_dashing(), hero.velocity().x.abs());
        let player = world.played().fold(world.player(), |best, hero| {
            if haste(&hero) > haste(&best) {
                hero
            } else {
                best
            }
        });
        let dash = player.is_dashing();
        let streak = mood.flow > STREAK_GHOSTS && mood.pace > 0.55;
        if player.is_dead() || !(dash || streak) {
            self.ghost_timer = 0.0;
            return;
        }
        self.ghost_timer -= dt;
        if self.ghost_timer <= 0.0 {
            self.ghost_timer = if dash { DASH_EVERY } else { STREAK_EVERY };
            let feet = player.feet();
            self.ghosts.push(Ghost {
                x: feet.x,
                y: feet.y,
                character: player.character(),
                facing: player.facing(),
                anim: player.anim(),
                tick: world.tick(),
                dash,
                age: 0.0,
            });
        }
    }

    /// Advances by `real` seconds of the player's time, of which `dt` passed
    /// in the game.
    pub fn update(&mut self, real: f32, dt: f32) {
        let clean = |dt: f32| {
            if dt.is_finite() {
                dt.clamp(0.0, MAX_DT)
            } else {
                0.0
            }
        };
        let (real, dt) = (clean(real), clean(dt));
        if self.freeze > 0.0 {
            self.freeze -= real;
        } else {
            self.slow_left = (self.slow_left - real).max(0.0);
        }

        // Small steps: a stiff spring blows up on a slow frame.
        let steps = (dt * 240.0).ceil().max(1.0);
        let h = dt / steps;
        for _ in 0..steps as u32 {
            let pull = -STIFFNESS * self.stretch - DAMPING * self.stretch_speed;
            self.stretch_speed += pull * h;
            self.stretch += self.stretch_speed * h;
            if self.stretch.abs() > MAX_STRETCH {
                self.stretch = self.stretch.clamp(-MAX_STRETCH, MAX_STRETCH);
                self.stretch_speed = 0.0;
            }
        }

        for ghost in &mut self.ghosts {
            ghost.age += dt;
        }
        self.ghosts.retain(|g| g.age < GHOST_SECS);
        for wave in &mut self.waves {
            wave.age += real;
        }
        self.waves.retain(|w| w.age < w.life);
        self.bump = (self.bump - real * 5.0).max(0.0);
        for flight in &mut self.flights {
            flight.age += real;
        }
        let flying = self.flights.len();
        self.flights.retain(|f| f.age < FLIGHT_SECS);
        if self.flights.len() < flying {
            self.bump = 1.0;
        }
    }

    fn freeze(&mut self, secs: f32) {
        self.freeze = self.freeze.max(secs);
    }

    fn slow(&mut self, pace: f32, secs: f32) {
        (self.slow_pace, self.slow_left, self.slow_total) = (pace, secs, secs);
    }

    fn kick(&mut self, speed: f32) {
        self.stretch_speed = speed;
    }

    fn wave(&mut self, x: f32, y: f32, life: f32, reach: f32, push: f32) {
        if self.waves.len() >= MAX_WAVES {
            self.waves.remove(0);
        }
        self.waves.push(Wave {
            x,
            y,
            age: 0.0,
            life,
            reach,
            push,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nicolo_bros::game::{Game, Input, Level, Party};

    const DT: f32 = 1.0 / 60.0;

    fn world() -> World {
        let rows = [
            "........................",
            "...P.......C.....G......",
            "########################",
        ];
        World::new(Level::parse(&rows.join("\n")).expect("test level parses"))
    }

    const STOMP: GameEvent = GameEvent::EnemyStomped { x: 100.0, y: 60.0 };

    #[test]
    fn an_impact_holds_time_for_a_moment_only() {
        let mut feel = Feel::new();
        assert_eq!(feel.pace(), 1.0);
        feel.on_events(&[STOMP], &world());
        assert!(feel.pace() < 0.1);
        for _ in 0..4 {
            feel.update(DT, DT * feel.pace());
        }
        assert_eq!(feel.pace(), 1.0);
    }

    #[test]
    fn a_great_moment_is_slow_and_time_comes_back() {
        let mut feel = Feel::new();
        feel.on_events(&[GameEvent::BossDefeated { x: 0.0, y: 0.0 }], &world());
        let mut paces = Vec::new();
        for _ in 0..120 {
            feel.update(DT, DT * feel.pace());
            paces.push(feel.pace());
        }
        assert!(paces.iter().any(|p| (0.2..0.4).contains(p)));
        assert!(paces[12..].windows(2).all(|w| w[1] >= w[0]), "only faster");
        assert_eq!(paces.last(), Some(&1.0));
    }

    #[test]
    fn the_hero_stretches_up_squashes_down_and_settles() {
        let mut feel = Feel::new();
        feel.on_events(&[GameEvent::Jumped], &world());
        feel.update(DT, DT);
        let (w, h) = feel.hero_scale();
        assert!(h > 1.02 && w < 1.0, "{w} {h}");
        feel.on_events(&[GameEvent::Landed { speed: 900.0 }], &world());
        feel.update(DT, DT);
        feel.update(DT, DT);
        assert!(feel.hero_scale().1 < 1.0);
        for _ in 0..120 {
            feel.update(DT, DT);
        }
        assert!((feel.hero_scale().1 - 1.0).abs() < 0.01);
        // Whatever comes, and however long the frame, it stays in bounds.
        for _ in 0..50 {
            feel.on_events(&[STOMP, GameEvent::Landed { speed: 1e9 }], &world());
            feel.update(5.0, 5.0);
            assert!((feel.hero_scale().1 - 1.0).abs() <= MAX_STRETCH + 1e-4);
        }
        feel.update(f32::NAN, f32::NAN);
        assert!(feel.hero_scale().1.is_finite());
    }

    #[test]
    fn a_coin_flies_to_the_counter_and_bumps_it() {
        let mut feel = Feel::new();
        let coin = GameEvent::CoinCollected { x: 9.0, y: 9.0 };
        feel.on_events(&[coin], &world());
        assert_eq!(feel.flights().len(), 1);
        let mut bumped = false;
        for _ in 0..60 {
            feel.update(DT, DT);
            bumped |= feel.bump() > 0.9;
        }
        assert!(bumped && feel.flights().is_empty() && feel.bump() == 0.0);
        feel.on_events(&[coin; 100], &world());
        assert_eq!(feel.flights().len(), MAX_FLIGHTS);
    }

    #[test]
    fn waves_grow_fade_and_never_outnumber_the_shader() {
        let view = View {
            left: 0.0,
            top: 0.0,
            zoom: 2.0,
            screen_w: 800.0,
            screen_h: 600.0,
        };
        let mut feel = Feel::new();
        feel.on_events(&[STOMP; 9], &world());
        assert_eq!(feel.rings(&view).len(), MAX_WAVES);
        let before = feel.rings(&view)[0];
        feel.update(0.1, 0.0);
        let after = feel.rings(&view)[0];
        assert!(after.radius > before.radius && after.push < before.push);
        assert_eq!((after.x, after.y), (200.0, 120.0));
        for _ in 0..10 {
            feel.update(0.1, 0.0);
        }
        assert!(feel.rings(&view).is_empty());
    }

    #[test]
    fn a_streak_at_a_run_leaves_images() {
        let world = world();
        let mut feel = Feel::new();
        let mut mood = Mood {
            pace: 1.0,
            flow: 0.3,
            ..Mood::default()
        };
        feel.trail(&world, &mood, DT);
        assert!(feel.ghosts().is_empty());
        mood.flow = 1.0;
        for _ in 0..60 {
            feel.trail(&world, &mood, DT);
            feel.update(DT, DT);
        }
        assert!((2..8).contains(&feel.ghosts().len()));
        assert!(feel.ghosts().iter().all(|g| !g.dash && g.alpha() > 0.0));
    }

    #[test]
    fn a_switch_leaves_the_ghosts_and_the_stretch_to_the_one_who_made_them() {
        let mut game = Game::with_level(world().level().clone());
        game.set_party(Party::both(Character::Lola));
        game.step(&Input {
            start_pressed: true,
            ..Input::default()
        });
        let mut feel = Feel::new();
        for dash_pressed in [true, false, false] {
            game.step(&Input {
                right: true,
                dash_pressed,
                ..Input::default()
            });
            feel.trail(game.world().unwrap(), &Mood::default(), DT);
        }
        feel.on_events(&[GameEvent::Jumped], game.world().unwrap());
        feel.update(DT, DT);
        assert_ne!(feel.hero_scale(), (1.0, 1.0));

        game.drain_events();
        game.step(&Input {
            switch_pressed: true,
            ..Input::default()
        });
        let events = game.drain_events();
        let world = game.world().unwrap();
        assert_eq!(world.player().character(), Character::Nico);
        feel.on_events(&events, world);
        assert_eq!(feel.hero_scale(), (1.0, 1.0));
        assert!(!feel.ghosts().is_empty());
        assert!(feel.ghosts().iter().all(|g| g.character == Character::Lola));
    }

    #[test]
    fn a_second_players_jump_stretches_nobody_else() {
        let mut feel = Feel::new();
        let second = [
            GameEvent::SecondPlayer(true),
            GameEvent::Jumped,
            GameEvent::SecondPlayer(false),
        ];
        feel.on_events(&second, &world());
        feel.update(DT, DT);
        assert_eq!(feel.hero_scale(), (1.0, 1.0));
        feel.on_events(&[GameEvent::Jumped], &world());
        feel.update(DT, DT);
        assert!(feel.hero_scale().1 > 1.02);
    }

    /// Lola, the second player's, dashes away from Nico.
    fn dashing() -> Game {
        let level = format!(
            "{}\n.P{}\n{}",
            ".".repeat(60),
            ".".repeat(58),
            "#".repeat(60)
        );
        let mut game = Game::with_level(Level::parse(&level).unwrap());
        game.set_party(Party::two_players(nicolo_bros::game::Character::Nico));
        game.step(&Input {
            start_pressed: true,
            ..Input::default()
        });
        for t in 0..70 {
            game.step(&Input {
                second: nicolo_bros::game::Pad {
                    right: true,
                    dash_pressed: t == 60,
                    ..nicolo_bros::game::Pad::NONE
                },
                ..Input::default()
            });
        }
        assert!(game.world().unwrap().partner().unwrap().is_dashing());
        game
    }

    #[test]
    fn whoever_dashes_leaves_a_trail_and_lands_where_they_are() {
        let game = dashing();
        let world = game.world().unwrap();
        let lola = world.partner().unwrap().feet().x;
        let mut feel = Feel::new();
        for _ in 0..8 {
            feel.trail(world, &Mood::default(), DT);
        }
        assert!(!feel.ghosts.is_empty());
        assert!(feel.ghosts.iter().all(|g| (g.x - lola).abs() < 40.0));

        // On a streak: whoever runs, not who stands.
        let mut game = game;
        for _ in 0..60 {
            game.step(&Input {
                second: nicolo_bros::game::Pad {
                    right: true,
                    run: true,
                    ..nicolo_bros::game::Pad::NONE
                },
                ..Input::default()
            });
        }
        let world = game.world().unwrap();
        assert!(!world.partner().unwrap().is_dashing());
        let streak = Mood {
            flow: 1.0,
            pace: 1.0,
            ..Mood::default()
        };
        let mut feel = Feel::new();
        feel.trail(world, &streak, DT);
        assert_eq!(feel.ghosts[0].x, world.partner().unwrap().feet().x);
    }
}
