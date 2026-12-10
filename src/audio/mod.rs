//! Sound: every effect and every bar of music comes from Sonomorph.
//!
//! SKELETON (nb-ajl). The audio worker (nb-fac) owns everything under
//! `src/audio/`, `audio/` and `build.rs`, and replaces this file. The
//! public surface below is what the frontend codes against; it may grow,
//! but these calls keep their meaning:
//!
//! - [`Audio::new`] never fails: without a device, or built without the
//!   `audio` feature, it plays silent and every call is a no-op;
//! - [`Audio::on_event`] starts the effect for a [`GameEvent`], once;
//! - [`Audio::on_screen`] picks the music for a [`Screen`]; asking for the
//!   music already playing changes nothing, so it is safe to call every frame;
//! - nothing here blocks the game loop.

use crate::events::{GameEvent, Screen};

/// Sound settings the player controls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioSettings {
    /// Master volume, 0 to 1.
    pub volume: f32,
    /// Everything silent, volume remembered.
    pub muted: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            volume: 0.8,
            muted: false,
        }
    }
}

/// The game's sound, on top of Sonomorph's mixer.
#[derive(Debug)]
pub struct Audio {
    settings: AudioSettings,
}

impl Audio {
    /// Opens the default audio device, or plays silent without one.
    pub fn new(settings: AudioSettings) -> Self {
        Self { settings }
    }

    /// True when nothing can be heard: no device, or no `audio` feature.
    pub fn is_silent(&self) -> bool {
        true
    }

    /// Plays the effect for `event`, if it has one.
    pub fn on_event(&mut self, _event: &GameEvent) {}

    /// Plays the music for `screen`. Idempotent.
    pub fn on_screen(&mut self, _screen: Screen) {}

    pub fn set_volume(&mut self, volume: f32) {
        self.settings.volume = volume.clamp(0.0, 1.0);
    }

    pub fn volume(&self) -> f32 {
        self.settings.volume
    }

    pub fn toggle_mute(&mut self) {
        self.settings.muted = !self.settings.muted;
    }

    pub fn is_muted(&self) -> bool {
        self.settings.muted
    }
}
