//! The band: what runs on the audio device's thread. Sonomorph's mixer plays
//! the effects and decides which loop is on and when it may start; the band
//! plays that loop itself, layer by layer, so the game can change the music
//! while it sounds:
//!
//! - each [`Layer`](super::Layer) has its own level, and a new one comes in on
//!   the next eighth note, never in the middle of a beat;
//! - a low-pass muffles the music and a high-pass lifts its bass out;
//! - the whole loop can slow down and recover, like a tape;
//! - [`Note`]s asked for by the game sound on the next sixteenth, in the
//!   chord the music is on.
//!
//! All the layers of a loop share one play head, so they cannot drift apart.
//! Like the mixer, it allocates nothing once built and never blocks.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use sonomorph::chip8::{mulaw, Command, Mixer, MixerConfig};

use super::cue::Cue;
use super::score::{Score, LAYERS};

/// How the music is mixed: what the director asks for, and the band eases to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blend {
    /// Each layer's level, by [`Layer`](super::Layer), 0 to 1.
    pub layers: [f32; LAYERS],
    /// The low-pass: 1 clear, 0 through a wall.
    pub open: f32,
    /// The high-pass: 0 none, 1 the bass is gone.
    pub lift: f32,
    /// Speed and pitch, 1 as written.
    pub rate: f32,
}

impl Blend {
    /// Base and tune, clear: a loop as it starts.
    pub const PLAIN: Blend = Blend {
        layers: [1.0, 1.0, 1.0, 0.0, 0.0],
        open: 1.0,
        lift: 0.0,
        rate: 1.0,
    };
}

/// A note the player's moves put in the music.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// A cue recorded at C5.
    pub sound: Cue,
    /// Which step of the chord, from its lowest note up.
    pub rung: u32,
    /// How many sixteenths after the one it is asked for on, or else after the next one.
    pub wait: u32,
    pub gain: f32,
    pub pan: f32,
}

/// What the game sends the band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    /// For Sonomorph's mixer.
    Mix(Command<Cue>),
    Blend(Blend),
    Note(Note),
}

/// Where the music is, in beats since its loop began, readable from the game's
/// thread. NaN when no music plays.
#[derive(Clone, Debug)]
pub struct Clock(Arc<AtomicU32>);

impl Default for Clock {
    fn default() -> Self {
        Self(Arc::new(AtomicU32::new(f32::NAN.to_bits())))
    }
}

impl Clock {
    pub fn beat(&self) -> Option<f32> {
        Some(f32::from_bits(self.0.load(Ordering::Relaxed))).filter(|b| !b.is_nan())
    }

    fn set(&self, beat: f32) {
        self.0.store(beat.to_bits(), Ordering::Relaxed);
    }
}

/// Frames between looks at the beat: well under a millisecond and a half.
const BLOCK: usize = 32;
/// Notes waiting for their sixteenth, at most.
const MAX_NOTES: usize = 32;
/// A note asked for this soon after a sixteenth (as a share of one) is played
/// at once: the player was on the beat, the frame was not.
const LATE: f32 = 0.3;
/// Where the layers stand from left to right.
const PANS: [f32; LAYERS] = [0.0, 0.0, 0.0, 0.3, -0.2];

/// How long changes take, in seconds.
const LAYER_IN: f32 = 0.06;
const LAYER_OUT: f32 = 0.6;
const FILTER: f32 = 0.12;
const RATE: f32 = 0.2;

/// The loop playing, or one fading out under it.
struct Track {
    cue: Cue,
    score: &'static Score,
    /// The play head, in samples.
    pos: f64,
    level: f32,
    target: f32,
}

impl Track {
    fn beat(&self) -> f32 {
        (self.pos / f64::from(super::SAMPLE_RATE)) as f32 * self.score.bpm / 60.0
    }
}

/// See the module documentation.
pub struct Band {
    mixer: Mixer<Cue>,
    /// The configuration asked for: the mixer's own has its music silent.
    config: MixerConfig,
    output_rate: f32,
    /// The playing loop first, then at most one fading out.
    tracks: Vec<Track>,
    /// The blend asked for; its layers wait for an eighth in `layers_to`.
    blend: Blend,
    layers_to: [f32; LAYERS],
    /// The blend as it sounds now.
    now: Blend,
    notes: Vec<Note>,
    sixteenth: i32,
    low: [[f32; 2]; 2],
    high: [f32; 2],
    music_level: f32,
    music_level_now: f32,
    music_on: bool,
    duck_secs: f32,
    duck_now: f32,
    volume: f32,
    volume_now: f32,
    clock: Clock,
}

impl Band {
    /// A band writing at `output_rate` Hz, telling `clock` where it is.
    pub fn new(config: MixerConfig, output_rate: u32, clock: Clock) -> Self {
        let silent_music = MixerConfig {
            music_gain: 0.0,
            ..config
        };
        Self {
            mixer: Mixer::with_config(silent_music, output_rate),
            config,
            output_rate: output_rate.max(1) as f32,
            tracks: Vec::with_capacity(3),
            blend: Blend::PLAIN,
            layers_to: Blend::PLAIN.layers,
            now: Blend::PLAIN,
            notes: Vec::with_capacity(MAX_NOTES),
            sixteenth: -1,
            low: [[0.0; 2]; 2],
            high: [0.0; 2],
            music_level: 1.0,
            music_level_now: 1.0,
            music_on: true,
            duck_secs: 0.0,
            duck_now: 1.0,
            volume: 1.0,
            volume_now: 1.0,
            clock,
        }
    }

    /// Carries out one order.
    pub fn apply(&mut self, order: Order) {
        match order {
            Order::Mix(command) => {
                match command {
                    Command::Play { duck, .. } => self.duck_secs = self.duck_secs.max(duck),
                    Command::MusicLevel(level) => self.music_level = level.clamp(0.0, 1.0),
                    Command::Volume(volume) => self.volume = volume.clamp(0.0, 1.0),
                    Command::Enable { music, .. } => self.music_on = music,
                    Command::Music(_) | Command::CutHeld => {}
                }
                self.mixer.apply(command);
            }
            Order::Blend(blend) => self.blend = blend,
            Order::Note(mut note) => {
                // A note this early in a sixteenth belongs to it, and so does the count of
                // those that follow it.
                let in_time = self
                    .playing()
                    .is_none_or(|track| (track.beat() * 4.0).fract() < LATE);
                let now = self.playing().is_none() || note.wait == 0;
                if in_time && now {
                    self.sound(note);
                } else if self.notes.len() < MAX_NOTES {
                    note.wait -= u32::from(in_time);
                    self.notes.push(note);
                }
            }
        }
    }

    /// Voices sounding now, the player's notes included.
    pub fn voice_count(&self) -> usize {
        self.mixer.voice_count()
    }

    /// The loop playing or fading in.
    pub fn music_track(&self) -> Option<Cue> {
        self.mixer.music_track()
    }

    /// The blend as it sounds now, part-way to the one asked for.
    pub fn sounding_blend(&self) -> &Blend {
        &self.now
    }

    /// Fills `out` (interleaved, `channels` per frame).
    pub fn render(&mut self, out: &mut [f32], channels: usize) {
        let channels = channels.max(1);
        for block in out.chunks_mut(BLOCK * channels) {
            self.keep_time();
            self.mixer.render(block, channels);
            self.follow_mixer();
            self.play_music(block, channels);
        }
        self.clock.set(self.playing().map_or(f32::NAN, Track::beat));
    }

    fn playing(&self) -> Option<&Track> {
        self.tracks.first().filter(|t| t.target > 0.0)
    }

    /// On a new sixteenth, plays the notes due; on a new eighth, lets the
    /// layers move.
    fn keep_time(&mut self) {
        let Some(track) = self.playing() else {
            self.sixteenth = -1;
            self.layers_to = self.blend.layers;
            self.notes.clear();
            return;
        };
        let sixteenth = (track.beat() * 4.0) as i32;
        if sixteenth == self.sixteenth {
            return;
        }
        self.sixteenth = sixteenth;
        if sixteenth % 2 == 0 {
            self.layers_to = self.blend.layers;
        }
        let mut i = 0;
        while i < self.notes.len() {
            if self.notes[i].wait == 0 {
                let note = self.notes.remove(i);
                self.sound(note);
            } else {
                self.notes[i].wait -= 1;
                i += 1;
            }
        }
    }

    fn sound(&mut self, note: Note) {
        let pitch = match self.playing() {
            Some(track) => track.score.note(track.beat(), note.rung),
            None => super::score::TITLE.note(0.0, note.rung),
        };
        self.mixer.apply(Command::Play {
            sound: note.sound,
            gain: note.gain,
            pan: note.pan,
            pitch: pitch * self.now.rate,
            duck: 0.0,
        });
    }

    /// The mixer says which loop is on (it holds one back under a fanfare);
    /// the band crossfades to it.
    fn follow_mixer(&mut self) {
        let wanted = self.mixer.music_track();
        if self.playing().map(|t| t.cue) == wanted {
            return;
        }
        for track in &mut self.tracks {
            track.target = 0.0;
        }
        self.tracks.retain(|t| t.level > 0.0);
        self.tracks.truncate(1);
        if let Some((cue, score)) = wanted.and_then(|cue| Some((cue, cue.score()?))) {
            self.tracks.insert(
                0,
                Track {
                    cue,
                    score,
                    pos: 0.0,
                    level: 0.0,
                    target: 1.0,
                },
            );
            self.sixteenth = -1;
        }
    }

    /// Adds the music to `block`, which holds the effects.
    fn play_music(&mut self, block: &mut [f32], channels: usize) {
        let dt = 1.0 / self.output_rate;
        let toward = |tau: f32| 1.0 - (-dt / tau).exp();
        let (layer_in, layer_out) = (toward(LAYER_IN), toward(LAYER_OUT));
        let (filter, rate) = (toward(FILTER), toward(RATE));
        let fade = dt / self.config.crossfade_secs;
        let step = f64::from(self.config.sample_rate) / f64::from(self.output_rate);
        // The filters hardly move in a block: their coefficients are set once.
        let pole =
            |hz: f32| 1.0 - (-std::f32::consts::TAU * hz.min(self.output_rate * 0.45) * dt).exp();
        let low = pole(300.0 * (18_000.0f32 / 300.0).powf(self.now.open));
        let high = pole(10.0 * (320.0f32 / 10.0).powf(self.now.lift));

        for frame in block.chunks_mut(channels) {
            for (now, to) in self.now.layers.iter_mut().zip(self.layers_to) {
                *now += (to - *now) * if to > *now { layer_in } else { layer_out };
            }
            self.now.open += (self.blend.open - self.now.open) * filter;
            self.now.lift += (self.blend.lift - self.now.lift) * filter;
            self.now.rate += (self.blend.rate - self.now.rate) * rate;

            let level = if self.music_on { self.music_level } else { 0.0 };
            self.music_level_now += (level - self.music_level_now) * (dt * 6.0).min(1.0);
            self.volume_now += (self.volume - self.volume_now) * (dt * 6.0).min(1.0);
            if self.duck_secs > 0.0 {
                self.duck_secs -= dt;
                self.duck_now += (self.config.duck_level - self.duck_now) * (dt * 30.0).min(1.0);
            } else {
                let release = dt / self.config.duck_release_secs * 4.0;
                self.duck_now += (1.0 - self.duck_now) * release.min(1.0);
            }

            let mut sides = [0.0f32; 2];
            for track in &mut self.tracks {
                track.level = if track.level < track.target {
                    (track.level + fade).min(track.target)
                } else {
                    (track.level - fade).max(track.target)
                };
                for (i, data) in track.score.layers.iter().enumerate() {
                    let gain = self.now.layers[i] * track.level;
                    if data.is_empty() || gain < 1e-4 {
                        continue;
                    }
                    let s = sample_at(data, track.pos) * gain;
                    sides[0] += s * (1.0 - PANS[i]);
                    sides[1] += s * (1.0 + PANS[i]);
                }
                let len = track.score.len() as f64;
                track.pos = (track.pos + step * f64::from(self.now.rate)) % len.max(1.0);
            }

            let gain = self.config.music_gain
                * self.music_level_now
                * self.duck_now
                * self.config.master
                * self.volume_now;
            for (side, s) in sides.iter_mut().enumerate() {
                for stage in &mut self.low {
                    stage[side] += (*s - stage[side]) * low;
                    *s = stage[side];
                }
                self.high[side] += (*s - self.high[side]) * high;
                *s = (*s - self.high[side] * self.now.lift) * gain;
            }
            match frame {
                [mono] => *mono = soft_limit(*mono + (sides[0] + sides[1]) * 0.5),
                [left, right, ..] => {
                    *left = soft_limit(*left + sides[0]);
                    *right = soft_limit(*right + sides[1]);
                }
                [] => {}
            }
        }
        self.tracks.retain(|t| t.target > 0.0 || t.level > 0.0);
    }
}

#[cfg(feature = "audio")]
impl sonomorph::output::Mix for Band {
    type Command = Order;

    fn apply(&mut self, order: Order) {
        Band::apply(self, order);
    }

    fn render(&mut self, out: &mut [f32], channels: usize) {
        Band::render(self, out, channels);
    }
}

/// Mu-law `data` at a fractional position, wrapping at the end.
fn sample_at(data: &[u8], pos: f64) -> f32 {
    let i = pos as usize;
    let frac = (pos - i as f64) as f32;
    let at = |i: usize| mulaw::sample(data[i % data.len()]);
    let a = at(i);
    a + (at(i + 1) - a) * frac
}

/// Transparent at normal levels, and never past full scale.
fn soft_limit(x: f32) -> f32 {
    const KNEE: f32 = 0.7;
    let over = x.abs() - KNEE;
    if over <= 0.0 {
        x
    } else {
        x.signum() * (KNEE + (1.0 - KNEE) * (over / (1.0 - KNEE)).tanh())
    }
}
