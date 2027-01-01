//! Sound: every effect and every bar of music comes from Sonomorph
//! (<https://github.com/chussenot/sonomorph>, 0.4.1), its chip8 engine.
//!
//! - [`cue`]: the sounds. `build.rs` renders each ABC score under `audio/`
//!   to 8-bit mu-law with `sonomorph::chip8::render_file`, and [`Cue`]
//!   embeds the bytes and implements `sonomorph::chip8::Sound`.
//! - [`director`]: which sound plays when. Pure: it turns [`GameEvent`]s,
//!   [`Screen`]s and the player's settings into `sonomorph::chip8::Command`s,
//!   and is tested against a headless `sonomorph::chip8::Mixer`.
//! - [`score`]: the loops in layers, with their tempo and harmony.
//! - [`band`]: Sonomorph's mixer plus the layered music, mixed live.
//! - [`Audio`]: the director plus, with the `audio` feature, a
//!   `sonomorph::output::Device` running the [`Band`] on the audio device's
//!   callback thread (cpal). Orders reach it over a channel, so nothing here
//!   blocks the game loop.
//!
//! What the frontend codes against:
//!
//! - [`Audio::new`] never fails: without a device, or built without the
//!   `audio` feature, it plays silent and every call is a no-op;
//! - [`Audio::on_event`] starts the effect for a [`GameEvent`], once;
//! - [`Audio::on_screen`] picks the music for a [`Screen`]; asking for the
//!   music already playing changes nothing, so it is safe to call every frame;
//! - [`Audio::on_mood`] bends the music to the moment, and
//!   [`Audio::beat`] says where it is, so the picture can move with it;
//! - nothing here blocks the game loop.
//!
//! The device plays until [`Audio`] is dropped; dropping it closes the stream.
//! `docs/audio.md` has the whole picture.

pub mod band;
pub mod cue;
pub mod director;
pub mod score;
#[cfg(test)]
mod tests;

pub use band::{Band, Blend, Note, Order};
pub use cue::{Cue, CueKind, SAMPLE_RATE};
pub use director::{Director, Tune};
pub use score::{Layer, Score};

use sonomorph::chip8::MixerConfig;

use crate::events::{GameEvent, Screen};
use crate::mood::Mood;
use band::Clock;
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
    output: Option<sonomorph::output::Device<Order>>,
    /// The band itself, when its sound goes to a file instead.
    tape: Option<Box<Band>>,
    clock: Clock,
    /// The beat shown to the game, in beats since the loop began.
    beat: f32,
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
        let clock = Clock::default();
        #[cfg(feature = "audio")]
        let band_clock = clock.clone();
        #[cfg(feature = "audio")]
        let output = match sonomorph::output::Device::open(move |rate| {
            Band::new(mixer_config(), rate, band_clock)
        }) {
            Ok(output) => Some(output),
            Err(err) => {
                eprintln!("audio: {err}; playing silent");
                None
            }
        };
        let mut audio = Self {
            director: Director::new(settings),
            #[cfg(feature = "audio")]
            output,
            tape: None,
            clock,
            beat: 0.0,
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
            tape: None,
            clock: Clock::default(),
            beat: 0.0,
        }
    }

    /// Opens no device either, but plays all the same: [`Audio::record`] takes
    /// the sound, at `rate` Hz.
    pub fn recording(settings: AudioSettings, rate: u32) -> Self {
        let mut audio = Self::silent(settings);
        let band = Band::new(mixer_config(), rate, audio.clock.clone());
        audio.tape = Some(Box::new(band));
        audio.send(audio.director.start());
        audio
    }

    /// The next `frames` of stereo sound, interleaved; silence unless this was
    /// made by [`Audio::recording`].
    pub fn record(&mut self, frames: usize) -> Vec<f32> {
        let mut out = vec![0.0; 2 * frames];
        if let Some(band) = &mut self.tape {
            band.render(&mut out, 2);
        }
        out
    }

    /// True when nothing can be heard: no device, or no `audio` feature.
    /// (Muting is not silence in this sense: see [`Audio::is_muted`].)
    pub fn is_silent(&self) -> bool {
        #[cfg(feature = "audio")]
        let device = self.output.is_some();
        #[cfg(not(feature = "audio"))]
        let device = false;
        !device && self.tape.is_none()
    }

    /// Plays the effect for `event`, if it has one.
    pub fn on_event(&mut self, event: &GameEvent) {
        let commands = self.director.event(event);
        self.send(commands);
        for note in self.director.notes(event) {
            self.order(Order::Note(note));
        }
    }

    /// Bends the music to `mood`. Call it every frame, after
    /// [`Audio::on_screen`] and before the frame's events. `hurry`: the time
    /// is nearly out.
    pub fn on_mood(&mut self, mood: &Mood, hurry: bool) {
        if let Some(blend) = self.director.mood(mood, hurry) {
            self.order(Order::Blend(blend));
        }
    }

    /// Where the music is, in beats, `dt` seconds after the last call. It
    /// runs smoothly between the device's buffers, and by itself at the
    /// loop's tempo when nothing can be heard.
    pub fn beat(&mut self, dt: f32) -> f32 {
        let Some(score) = self.director.music().and_then(Cue::score) else {
            return self.beat;
        };
        self.beat += dt * score.bpm / 60.0;
        if let Some(heard) = self.clock.beat() {
            let off = heard - self.beat;
            // Far off, it is another loop or its start: jump. Near, lean.
            self.beat += if off.abs() > 0.5 { off } else { off * 0.15 };
        }
        self.beat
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

    /// Hands the commands to the band's thread. Never blocks.
    fn send(&mut self, commands: Commands) {
        for command in commands {
            self.order(Order::Mix(command));
        }
    }

    fn order(&mut self, order: Order) {
        if let Some(band) = &mut self.tape {
            band.apply(order);
        }
        #[cfg(feature = "audio")]
        if let Some(output) = &self.output {
            output.send(order);
        }
    }
}
