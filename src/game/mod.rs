//! The simulation: physics, level, player, enemies and game state.
//!
//! Pure Rust and deterministic: no macroquad, no Sonomorph, no clock, no
//! randomness. [`Game::step`] advances exactly [`TICK`] seconds, so the same
//! inputs give the same game on any machine, and the whole game runs headless
//! in tests.
//!
//! # Driving it
//!
//! Each frame, the frontend builds an [`Input`], calls [`Game::step`] once per
//! elapsed [`TICK`] (fixed-timestep accumulator), then drains
//! [`Game::drain_events`] once and draws. `*_pressed` fields are edges: set
//! them for ONE step only (clear them after the first step of a frame), or a
//! press is seen twice — a doubled `pause_pressed` would pause and unpause.
//!
//! # Screens
//!
//! - [`Screen::Title`] --`start_pressed`--> [`Screen::Playing`] with a fresh
//!   [`World`] (score, lives, coins and enemies all reset).
//! - `Playing` --`pause_pressed`--> [`Screen::Paused`]
//!   --`pause_pressed` or `start_pressed`--> `Playing`.
//! - Reaching the goal: [`GameEvent::LevelComplete`] and
//!   [`Screen::LevelComplete`]; `start_pressed` goes back to `Title`.
//! - Losing the last life: [`GameEvent::GameOver`] (after the death sequence)
//!   and [`Screen::GameOver`]; `start_pressed` goes back to `Title`.
//!
//! # What to draw: the read API
//!
//! [`Game::world`] is `Some` on every screen but `Title` (on `Paused`,
//! `LevelComplete` and `GameOver` it is the frozen world, to draw behind the
//! overlay). Everything is in world pixels, y down, tiles [`TILE`] = 32 px.
//!
//! - [`World::level`]: [`Level::width`]/[`Level::height`] in tiles,
//!   [`Level::width_px`]/[`Level::height_px`] to clamp the camera,
//!   [`Level::tile`]`(tx, ty)` → [`Tile`] (`Air`, `Ground`, `Brick`, `OneWay`,
//!   `Spikes`).
//! - [`World::player`]: [`Player::aabb`], [`Player::feet`],
//!   [`Player::velocity`], [`Player::facing`], [`Player::on_ground`],
//!   [`Player::anim`] → [`PlayerAnim`] (`Idle`, `Walk`, `Run`, `Skid`, `Jump`,
//!   `Fall`, `Hurt`, `Dead`), [`Player::is_invulnerable`] (blink),
//!   [`Player::death_progress`].
//! - [`World::enemies`]: [`Enemy::kind`] ([`EnemyKind::Walker`],
//!   [`EnemyKind::Hopper`]), [`Enemy::aabb`], [`Enemy::facing`],
//!   [`Enemy::state`] → [`EnemyState`], [`Enemy::crouch_progress`] (hopper
//!   telegraph), [`Enemy::squash_progress`], [`Enemy::id`] (stable).
//! - [`World::familiar`]: Lola's cat, `None` for Nico: [`Familiar::feet`],
//!   [`Familiar::facing`], [`Familiar::anim`], [`Familiar::is_ready`] (eyes).
//! - [`World::coins`] (centre, `collected`), [`World::checkpoints`] (base,
//!   `activated`), [`World::goal`] (base).
//! - HUD: [`World::score`], [`World::coin_count`], [`World::lives`],
//!   [`World::hearts`] / [`World::max_hearts`], [`World::time_left_secs`],
//!   [`World::time_bonus`] (on the victory screen).
//! - Animation clocks: [`World::tick`] (steps played in this session) and
//!   [`Game::ticks`] (every step since start, for the title screen).
//!
//! Tuning constants live next to what they tune: [`player`], [`enemy`],
//! [`world`].

pub mod autopilot;
pub mod character;
pub mod enemy;
pub mod familiar;
pub mod level;
pub mod physics;
pub mod player;
pub mod world;

#[cfg(test)]
mod tests;

pub use crate::events::{GameEvent, Screen};
pub use character::Character;
pub use enemy::{Enemy, EnemyKind, EnemyState};
pub use familiar::{Familiar, FamiliarAnim};
pub use level::{Cell, EnemySpawn, Level, LevelError, Tile, TILE};
pub use physics::{Aabb, Facing, Vec2};
pub use player::{DeathCause, Player, PlayerAnim};
pub use world::{Checkpoint, Coin, Goal, World, WorldStatus};

/// One simulation step, in seconds.
pub const TICK: f32 = 1.0 / 120.0;

/// The player's controls for one step. `*_pressed` fields are edges (true on
/// the step the button went down); the others are levels (held).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    /// Jump button held (variable jump height).
    pub jump: bool,
    /// Jump button went down this step.
    pub jump_pressed: bool,
    /// Run modifier held.
    pub run: bool,
    /// Start / confirm went down this step (menus, restart).
    pub start_pressed: bool,
    /// Pause went down this step.
    pub pause_pressed: bool,
    /// Dash went down this step (ignored by characters that cannot dash).
    pub dash_pressed: bool,
    /// The cat was called this step (ignored by characters without one).
    pub familiar_pressed: bool,
}

/// The whole game: which screen is showing and the world in play.
#[derive(Debug)]
pub struct Game {
    screen: Screen,
    level: Level,
    world: Option<World>,
    events: Vec<GameEvent>,
    ticks: u64,
    high_score: u32,
    character: Character,
    /// Left/right held at the last step, to turn them into title-screen edges.
    prev_dir: (bool, bool),
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    /// On the title screen, with the shipped level loaded.
    pub fn new() -> Self {
        Self::with_level(Level::level1())
    }

    /// On the title screen, playing `level` when started.
    pub fn with_level(level: Level) -> Self {
        Self {
            screen: Screen::Title,
            level,
            world: None,
            events: Vec::new(),
            ticks: 0,
            high_score: 0,
            character: Character::default(),
            prev_dir: (false, false),
        }
    }

    /// Advance the game by one [`TICK`].
    pub fn step(&mut self, input: &Input) {
        self.ticks += 1;
        let prev = std::mem::replace(&mut self.prev_dir, (input.left, input.right));
        match self.screen {
            Screen::Title => {
                let all = Character::ALL;
                let at = all.iter().position(|c| *c == self.character).unwrap_or(0);
                if input.right && !prev.1 {
                    self.character = all[(at + 1) % all.len()];
                } else if input.left && !prev.0 {
                    self.character = all[(at + all.len() - 1) % all.len()];
                }
                if input.start_pressed {
                    self.world = Some(World::with_character(self.level.clone(), self.character));
                    self.screen = Screen::Playing;
                }
            }
            Screen::Playing => {
                if input.pause_pressed {
                    self.screen = Screen::Paused;
                    return;
                }
                let Some(world) = self.world.as_mut() else {
                    self.screen = Screen::Title;
                    return;
                };
                world.step(input, &mut self.events);
                let (status, score) = (world.status(), world.score());
                match status {
                    WorldStatus::Playing => {}
                    WorldStatus::Complete => self.screen = Screen::LevelComplete,
                    WorldStatus::GameOver => self.screen = Screen::GameOver,
                }
                if status != WorldStatus::Playing {
                    self.high_score = self.high_score.max(score);
                }
            }
            Screen::Paused => {
                if input.pause_pressed || input.start_pressed {
                    self.screen = Screen::Playing;
                }
            }
            Screen::LevelComplete | Screen::GameOver => {
                if input.start_pressed {
                    self.world = None;
                    self.screen = Screen::Title;
                }
            }
        }
    }

    /// The events since the last call, each exactly once.
    pub fn drain_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }

    /// The session in play: `Some` on every screen but [`Screen::Title`].
    pub fn world(&self) -> Option<&World> {
        self.world.as_ref()
    }

    /// Every step since the game started, on any screen. Monotonic.
    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    /// The character picked for the next run.
    pub fn character(&self) -> Character {
        self.character
    }

    /// Picks the character for the next run (what the title screen does).
    pub fn set_character(&mut self, character: Character) {
        self.character = character;
    }

    /// Best final score of any finished run (goal or game over) since start.
    pub fn high_score(&self) -> u32 {
        self.high_score
    }
}
