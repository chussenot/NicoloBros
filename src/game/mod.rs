//! The simulation: physics, level, player, enemies and game state.
//!
//! SKELETON (nb-ajl). The core worker (nb-5ng) owns everything under
//! `src/game/` and replaces this file. What must stay true for the other
//! owners:
//!
//! - no dependency on macroquad or Sonomorph: this module is pure Rust and
//!   tested headless;
//! - fixed timestep: [`Game::step`] advances exactly [`TICK`] seconds, so the
//!   same inputs give the same game on any machine;
//! - [`Game::drain_events`] hands over each [`GameEvent`] exactly once;
//! - [`Game::screen`] says which screen is showing.
//!
//! The read-only accessors the frontend draws from are the core worker's to
//! design; they are documented in its handoff.

use crate::events::{GameEvent, Screen};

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
}

/// The whole game: which screen is showing and the world in play.
#[derive(Debug)]
pub struct Game {
    screen: Screen,
    events: Vec<GameEvent>,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    pub fn new() -> Self {
        Self {
            screen: Screen::Title,
            events: Vec::new(),
        }
    }

    /// Advance the game by one [`TICK`].
    pub fn step(&mut self, input: &Input) {
        if input.start_pressed && self.screen == Screen::Title {
            self.screen = Screen::Playing;
        }
    }

    /// The events since the last call, each exactly once.
    pub fn drain_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }
}
