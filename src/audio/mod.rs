//! Sound: every effect and every bar of music comes from Sonomorph
//! (<https://github.com/chussenot/sonomorph>, 0.4.1), its chip8 engine.
//!
//! - [`cue`]: the sounds. `build.rs` renders each ABC score under `audio/`
//!   to 8-bit mu-law with `sonomorph::chip8::render_file`, and [`Cue`]
//!   embeds the bytes and implements `sonomorph::chip8::Sound`.
//! - [`director`]: which sound plays when. Pure: it turns [`GameEvent`]s,
//!   [`Screen`]s and the player's settings into `sonomorph::chip8::Command`s,
//!   and is tested against a headless `sonomorph::chip8::Mixer`.
//! - [`Audio`]: the director plus, with the `audio` feature, a
//!   `sonomorph::chip8::Output`: Sonomorph's mixer running on the audio
//!   device's callback thread (cpal). Commands reach it over a channel, so
//!   nothing here blocks the game loop.
//!
//! What the frontend codes against:
//!
//! - [`Audio::new`] never fails: without a device, or built without the
//!   `audio` feature, it plays silent and every call is a no-op;
//! - [`Audio::on_event`] starts the effect for a [`GameEvent`], once;
//! - [`Audio::on_screen`] picks the music for a [`Screen`]; asking for the
//!   music already playing changes nothing, so it is safe to call every frame;
//! - nothing here blocks the game loop.
//!
//! The device plays until [`Audio`] is dropped; dropping it closes the stream.
//! `docs/audio.md` has the whole picture.

pub mod cue;
pub mod director;
#[cfg(test)]
mod tests;

pub use cue::{Cue, CueKind, SAMPLE_RATE};
pub use director::{Director, Tune};

use sonomorph::chip8::MixerConfig;

use crate::events::{GameEvent, Screen};
use director::Commands;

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

/// The mixer configuration the game plays with: Sonomorph's defaults (the
/// levels BRYX is mixed at), reading the cues at the rate `build.rs`
/// rendered them at.
pub fn mixer_config() -> MixerConfig {
    MixerConfig {
        sample_rate: SAMPLE_RATE as f32,
        ..MixerConfig::default()
    }
}

/// The game's sound, on top of Sonomorph's mixer.
pub struct Audio {
    director: Director,
    /// The device stream; `None` when there is no device.
    #[cfg(feature = "audio")]
    output: Option<sonomorph::chip8::Output<Cue>>,
}

impl std::fmt::Debug for Audio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Audio")
            .field("settings", &self.director.settings())
            .field("music", &self.director.music())
            .field("silent", &self.is_silent())
            .finish()
    }
}

impl Audio {
    /// Opens the default audio device, or plays silent without one (one
    /// line on stderr says why).
    pub fn new(settings: AudioSettings) -> Self {
        #[cfg(feature = "audio")]
        let output = match sonomorph::chip8::Output::open_with(mixer_config()) {
            Ok(output) => Some(output),
            Err(err) => {
                eprintln!("audio: {err}; playing silent");
                None
            }
        };
        let audio = Self {
            director: Director::new(settings),
            #[cfg(feature = "audio")]
            output,
        };
        audio.send(audio.director.start());
        audio
    }

    /// Never opens a device: everything is accepted and nothing is heard.
    /// For tests, and for a frontend run with sound switched off.
    pub fn silent(settings: AudioSettings) -> Self {
        Self {
            director: Director::new(settings),
            #[cfg(feature = "audio")]
            output: None,
        }
    }

    /// True when nothing can be heard: no device, or no `audio` feature.
    /// (Muting is not silence in this sense: see [`Audio::is_muted`].)
    pub fn is_silent(&self) -> bool {
        #[cfg(feature = "audio")]
        return self.output.is_none();
        #[cfg(not(feature = "audio"))]
        true
    }

    /// Plays the effect for `event`, if it has one.
    pub fn on_event(&mut self, event: &GameEvent) {
        let commands = self.director.event(event);
        self.send(commands);
    }

    /// Plays the music for `screen`. Idempotent: safe to call every frame.
    pub fn on_screen(&mut self, screen: Screen) {
        let commands = self.director.screen(screen);
        self.send(commands);
    }

    /// What plays during the level. Idempotent: safe to call every frame, and
    /// before [`Audio::on_screen`] when a level starts.
    pub fn on_tune(&mut self, tune: Tune) {
        let commands = self.director.tune(tune);
        self.send(commands);
    }

    /// Where the camera is, so coins, stomps and checkpoints pan with their
    /// position: its centre x and half its width, in world pixels. Optional;
    /// until it is called they play centred. Cheap: call it every frame.
    pub fn set_view(&mut self, center_x: f32, half_width: f32) {
        self.director.set_view(center_x, half_width);
    }

    /// The master volume, clamped to 0..1 (NaN is ignored). It eases over a
    /// moment, so a slider does not step. While muted it is remembered.
    pub fn set_volume(&mut self, volume: f32) {
        let commands = self.director.set_volume(volume);
        self.send(commands);
    }

    pub fn volume(&self) -> f32 {
        self.director.settings().volume
    }

    pub fn toggle_mute(&mut self) {
        let commands = self.director.toggle_mute();
        self.send(commands);
    }

    pub fn set_muted(&mut self, muted: bool) {
        let commands = self.director.set_muted(muted);
        self.send(commands);
    }

    pub fn is_muted(&self) -> bool {
        self.director.settings().muted
    }

    /// The current settings, to save them.
    pub fn settings(&self) -> AudioSettings {
        self.director.settings()
    }

    /// Hands the commands to the mixer's thread. Never blocks.
    fn send(&self, commands: Commands) {
        #[cfg(feature = "audio")]
        if let Some(output) = &self.output {
            for command in commands {
                output.send(command);
            }
        }
        #[cfg(not(feature = "audio"))]
        drop(commands);
    }
}
