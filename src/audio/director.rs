//! The director: which sound plays when, at what level, where and at what
//! pitch. Pure and deterministic: it turns what the game says
//! ([`GameEvent`], [`Screen`]) and what the player sets (volume, mute) into
//! Sonomorph mixer [`Command`]s, and never touches a device. [`super::Audio`]
//! sends what it returns; the tests feed it to a headless
//! [`sonomorph::chip8::Mixer`].
//!
//! Its rules:
//!
//! - **Music follows the screen**, and a command goes out only when the
//!   wanted track or level changes: the frontend calls
//!   [`Director::screen`] every frame, and a repeated screen returns nothing.
//!   Title plays the title loop; Map the map loop; Playing the loop of the
//!   [`Tune`] the level asks for ([`Director::tune`]); Paused the same loop at [`PAUSED_MUSIC_LEVEL`]; LevelComplete and GameOver fade the
//!   music out under their stinger and leave silence until the next screen.
//! - **A stinger plays once per ending**, whether the game reports the
//!   ending as an event, as a screen, or both, in either order.
//! - **Moving on cuts what holds the music**: entering Title, or Playing
//!   from anywhere but Paused, sends [`Command::CutHeld`] first, so a
//!   stinger the player skipped does not delay the next track.
//! - **A death on the last life is the game-over stinger only**: `Die`
//!   holds the music, so the stinger fades it with `CutHeld` if it started
//!   first, and a death reported after the game-over is not played.
//! - **Effects scale with the game**: a landing sounds only above
//!   [`LAND_MIN_SPEED`], louder and lower the harder it hits; stomps without
//!   touching the ground climb a whole tone each; jumps rotate through four
//!   barely different pitches so a run of them does not machine-gun.
//!   Coins, stomps and checkpoints pan with their x position once
//!   [`Director::set_view`] has said where the camera is.

use sonomorph::chip8::Command;

use super::cue::Cue;
use super::AudioSettings;
use crate::events::{GameEvent, Screen};

/// What plays during a level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tune {
    #[default]
    Meadow,
    Cave,
    Glacier,
    /// Whatever the world, while its boss is awake.
    Boss,
}

impl Tune {
    fn cue(self) -> Cue {
        match self {
            Tune::Meadow => Cue::Level,
            Tune::Cave => Cue::Caverns,
            Tune::Glacier => Cue::Glacier,
            Tune::Boss => Cue::Boss,
        }
    }
}

/// What the director asks of the mixer, in the game's cues.
pub type Commands = Vec<Command<Cue>>;

/// The music's level (0 to 1) while the game is paused.
pub const PAUSED_MUSIC_LEVEL: f32 = 0.3;

/// Below this downward speed at impact (px/s) a landing is silent: stepping
/// off a ledge, a tiny hop.
pub const LAND_MIN_SPEED: f32 = 180.0;

/// At and above this downward speed (px/s) a landing is as heavy as it
/// sounds.
pub const LAND_HEAVY_SPEED: f32 = 900.0;

/// How far left or right a sound at the edge of the view is panned.
pub const PAN_WIDTH: f32 = 0.6;

const JUMP_GAIN: f32 = 0.5;
const DASH_GAIN: f32 = 0.55;
const MEOW_GAIN: f32 = 0.5;
const SWIPE_GAIN: f32 = 0.7;
/// Cycled through, one jump at a time: within a third of a semitone.
const JUMP_PITCHES: [f32; 4] = [1.0, 1.018, 0.988, 1.009];
const LAND_GAIN_SOFT: f32 = 0.3;
const LAND_GAIN_HEAVY: f32 = 0.75;
const COIN_GAIN: f32 = 0.55;
const STOMP_GAIN: f32 = 0.8;
/// A stomp combo climbs a whole tone a stomp, up to this many steps.
const STOMP_COMBO_STEPS: u32 = 5;
const HURT_GAIN: f32 = 0.7;
const HURT_DUCK: f32 = 0.25;
const DIE_GAIN: f32 = 0.8;
const CHECKPOINT_GAIN: f32 = 0.65;
const CHECKPOINT_DUCK: f32 = 0.4;
const BOSS_GAIN: f32 = 0.8;
const BOSS_DUCK: f32 = 0.5;
const MAP_GAIN: f32 = 0.3;
const STINGER_GAIN: f32 = 0.85;

/// The sound director. See the module documentation for its rules.
#[derive(Clone, Debug)]
pub struct Director {
    settings: AudioSettings,
    /// The screen last seen; `None` before the first.
    screen: Option<Screen>,
    /// What plays during the level.
    tune: Tune,
    /// The track last asked of the mixer; `None` before the first request.
    music: Option<Option<Cue>>,
    /// The music level last asked of the mixer (the mixer starts at 1).
    music_level: f32,
    /// The stinger played since the player last entered play.
    stinger: Option<Cue>,
    /// Jumps so far, to pick each one's pitch.
    jumps: usize,
    /// Stomps since the player last touched the ground.
    combo: u32,
    /// The camera's centre x and half width, in world pixels.
    view: Option<(f32, f32)>,
}

impl Director {
    pub fn new(settings: AudioSettings) -> Self {
        let volume = if settings.volume.is_nan() {
            AudioSettings::default().volume
        } else {
            settings.volume.clamp(0.0, 1.0)
        };
        Self {
            settings: AudioSettings { volume, ..settings },
            screen: None,
            tune: Tune::default(),
            music: None,
            music_level: 1.0,
            stinger: None,
            jumps: 0,
            combo: 0,
            view: None,
        }
    }

    /// What a fresh mixer needs before anything plays: the player's volume.
    pub fn start(&self) -> Commands {
        vec![Command::Volume(self.output_volume())]
    }

    /// What the level in play asks for. In a level the music changes with it
    /// at once; elsewhere it is remembered for the next level.
    pub fn tune(&mut self, tune: Tune) -> Commands {
        let mut out = Vec::new();
        if std::mem::replace(&mut self.tune, tune) != tune
            && matches!(self.screen, Some(Screen::Playing | Screen::Paused))
        {
            self.music_to(Some(tune.cue()), &mut out);
        }
        out
    }

    /// The screen showing now. Returns nothing unless it changed.
    pub fn screen(&mut self, screen: Screen) -> Commands {
        let mut out = Vec::new();
        let previous = self.screen.replace(screen);
        if previous == Some(screen) {
            return out;
        }
        let moving_on = match screen {
            Screen::Title | Screen::Map => true,
            Screen::Playing => previous != Some(Screen::Paused),
            _ => false,
        };
        if moving_on {
            self.stinger = None;
            self.combo = 0;
            if previous.is_some() {
                out.push(Command::CutHeld);
            }
        }
        match screen {
            Screen::Title => {
                self.music_level_to(1.0, &mut out);
                self.music_to(Some(Cue::Title), &mut out);
            }
            Screen::Map => {
                self.music_level_to(1.0, &mut out);
                self.music_to(Some(Cue::Map), &mut out);
            }
            Screen::Playing => {
                self.music_level_to(1.0, &mut out);
                self.music_to(Some(self.tune.cue()), &mut out);
            }
            Screen::Paused => {
                self.music_level_to(PAUSED_MUSIC_LEVEL, &mut out);
                self.music_to(Some(self.tune.cue()), &mut out);
            }
            Screen::LevelComplete => self.ending(Cue::LevelClear, &mut out),
            Screen::GameOver => self.ending(Cue::GameOver, &mut out),
        }
        out
    }

    /// Something that happened in the game, once.
    pub fn event(&mut self, event: &GameEvent) -> Commands {
        let mut out = Vec::new();
        match *event {
            GameEvent::Jumped => {
                let pitch = JUMP_PITCHES[self.jumps % JUMP_PITCHES.len()];
                self.jumps = self.jumps.wrapping_add(1);
                out.push(play(Cue::Jump, JUMP_GAIN, 0.0, pitch, 0.0));
            }
            GameEvent::DashStarted { x, .. } => {
                out.push(play(Cue::Dash, DASH_GAIN, self.pan(x), 1.0, 0.0))
            }
            // The end of a dash is a visual puff only.
            GameEvent::DashEnded { .. } => {}
            GameEvent::CatSent { x, .. } => {
                out.push(play(Cue::Meow, MEOW_GAIN, self.pan(x), 1.0, 0.0))
            }
            // The player's stomp combo is not the cat's: its pitch is fixed.
            GameEvent::CatStruck { x, .. } => {
                out.push(play(Cue::Swipe, SWIPE_GAIN, self.pan(x), 1.0, 0.0))
            }
            // A growl: the same hit, low.
            GameEvent::BossWoke { x, .. } => {
                out.push(play(Cue::BossHit, BOSS_GAIN, self.pan(x), 0.6, 0.0))
            }
            GameEvent::BossHit { x, .. } => {
                out.push(play(Cue::BossHit, BOSS_GAIN, self.pan(x), 1.0, 0.0))
            }
            GameEvent::BossDefeated { x, .. } => {
                out.push(play(Cue::BossDown, BOSS_GAIN, self.pan(x), 1.0, BOSS_DUCK))
            }
            GameEvent::MapMoved => out.push(play(Cue::Jump, MAP_GAIN, 0.0, 1.2, 0.0)),
            GameEvent::PathOpened => {
                out.push(play(Cue::Checkpoint, CHECKPOINT_GAIN, 0.0, 1.0, 0.0))
            }
            // Visual only.
            GameEvent::CatPuffed { .. } | GameEvent::CatIdle { .. } => {}
            GameEvent::Landed { speed } => {
                self.combo = 0;
                // A NaN speed is no impact: silent too.
                if speed.is_nan() || speed < LAND_MIN_SPEED {
                    return out;
                }
                let impact = ((speed - LAND_MIN_SPEED) / (LAND_HEAVY_SPEED - LAND_MIN_SPEED))
                    .clamp(0.0, 1.0);
                let gain = LAND_GAIN_SOFT + (LAND_GAIN_HEAVY - LAND_GAIN_SOFT) * impact;
                let pitch = 1.05 - 0.12 * impact;
                out.push(play(Cue::Land, gain, 0.0, pitch, 0.0));
            }
            GameEvent::CoinCollected { x, .. } => {
                out.push(play(Cue::Coin, COIN_GAIN, self.pan(x), 1.0, 0.0));
            }
            GameEvent::EnemyStomped { x, .. } => {
                let step = self.combo.min(STOMP_COMBO_STEPS);
                self.combo = self.combo.saturating_add(1);
                let pitch = 2f32.powf(2.0 * step as f32 / 12.0);
                out.push(play(Cue::Stomp, STOMP_GAIN, self.pan(x), pitch, 0.0));
            }
            GameEvent::PlayerHurt => {
                out.push(play(Cue::Hurt, HURT_GAIN, 0.0, 1.0, HURT_DUCK));
            }
            GameEvent::PlayerDied => {
                let over =
                    self.stinger == Some(Cue::GameOver) || self.screen == Some(Screen::GameOver);
                if !over {
                    out.push(play(Cue::Die, DIE_GAIN, 0.0, 1.0, Cue::Die.seconds()));
                }
            }
            GameEvent::CheckpointReached { x, .. } => {
                let pan = self.pan(x);
                out.push(play(
                    Cue::Checkpoint,
                    CHECKPOINT_GAIN,
                    pan,
                    1.0,
                    CHECKPOINT_DUCK,
                ));
            }
            GameEvent::LevelComplete => self.ending(Cue::LevelClear, &mut out),
            GameEvent::GameOver => self.ending(Cue::GameOver, &mut out),
        }
        out
    }

    /// Where the camera is, so positioned sounds can pan: its centre x and
    /// half its width, in world pixels. Until this is called they play
    /// centred.
    pub fn set_view(&mut self, center_x: f32, half_width: f32) {
        self.view = (center_x.is_finite() && half_width.is_finite() && half_width > 0.0)
            .then_some((center_x, half_width));
    }

    /// The player's volume, clamped to 0..1; NaN is ignored.
    pub fn set_volume(&mut self, volume: f32) -> Commands {
        if volume.is_nan() {
            return Vec::new();
        }
        let volume = volume.clamp(0.0, 1.0);
        if volume == self.settings.volume {
            return Vec::new();
        }
        self.settings.volume = volume;
        if self.settings.muted {
            // Remembered for unmute; nothing to hear now.
            Vec::new()
        } else {
            vec![Command::Volume(volume)]
        }
    }

    /// Mute everything (the volume is remembered) or unmute.
    pub fn set_muted(&mut self, muted: bool) -> Commands {
        if muted == self.settings.muted {
            return Vec::new();
        }
        self.settings.muted = muted;
        vec![Command::Volume(self.output_volume())]
    }

    pub fn toggle_mute(&mut self) -> Commands {
        self.set_muted(!self.settings.muted)
    }

    pub fn settings(&self) -> AudioSettings {
        self.settings
    }

    /// The music track the director last asked for: `None` for silence or
    /// before the first screen.
    pub fn music(&self) -> Option<Cue> {
        self.music.flatten()
    }

    fn output_volume(&self) -> f32 {
        if self.settings.muted {
            0.0
        } else {
            self.settings.volume
        }
    }

    fn music_to(&mut self, track: Option<Cue>, out: &mut Commands) {
        if self.music != Some(track) {
            self.music = Some(track);
            out.push(Command::Music(track));
        }
    }

    fn music_level_to(&mut self, level: f32, out: &mut Commands) {
        if self.music_level != level {
            self.music_level = level;
            out.push(Command::MusicLevel(level));
        }
    }

    /// A level or a run ends: once, the music fades and the stinger plays.
    fn ending(&mut self, stinger: Cue, out: &mut Commands) {
        if self.stinger.is_some() {
            return;
        }
        self.stinger = Some(stinger);
        // A death still sounding (the last life) gives way to the stinger.
        out.push(Command::CutHeld);
        self.music_to(None, out);
        out.push(play(stinger, STINGER_GAIN, 0.0, 1.0, stinger.seconds()));
    }

    fn pan(&self, x: f32) -> f32 {
        match self.view {
            Some((center, half_width)) if x.is_finite() => {
                ((x - center) / half_width).clamp(-1.0, 1.0) * PAN_WIDTH
            }
            _ => 0.0,
        }
    }
}

fn play(sound: Cue, gain: f32, pan: f32, pitch: f32, duck: f32) -> Command<Cue> {
    Command::Play {
        sound,
        gain,
        pan,
        pitch,
        duck,
    }
}
