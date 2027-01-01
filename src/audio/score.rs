//! The music's scores as the game mixes them: each loop split into layers of
//! one length, with its tempo and its harmony. `build.rs` writes the
//! constants from the `% @layer` and `% @chords` lines of `audio/music/*.abc`.

/// The parts of a loop, each of which the game can raise or hush alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Layer {
    /// Bass and chords: what never stops.
    Base,
    /// Drums: they come in with the player's pace.
    Groove,
    /// The tune.
    Lead,
    /// Running chord tones, for a streak.
    Spark,
    /// The root insisting, near danger.
    Danger,
}

/// How many [`Layer`]s there are.
pub const LAYERS: usize = 5;

/// One loop.
#[derive(Debug, PartialEq)]
pub struct Score {
    pub bpm: f32,
    /// Two triads a bar, in semitones above C; empty when the score does not
    /// say.
    pub chords: &'static [[u8; 3]],
    /// Mu-law, by [`Layer`]: all of one length, or empty.
    pub layers: [&'static [u8]; LAYERS],
}

impl Score {
    pub const fn layer(&self, layer: Layer) -> &'static [u8] {
        self.layers[layer as usize]
    }

    /// The length of a pass, in samples.
    pub const fn len(&self) -> usize {
        self.layers[Layer::Base as usize].len()
    }

    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The pitch, as a playback rate for a sound recorded at C5, of step
    /// `rung` up the chord in force at `beat`. Rungs climb two octaves and
    /// come back down, so a long streak goes on moving.
    pub fn note(&self, beat: f32, rung: u32) -> f32 {
        const C_MAJOR: [u8; 3] = [0, 4, 7];
        let half_bar = (beat.max(0.0) / 2.0) as usize;
        let chord = match self.chords.len() {
            0 => C_MAJOR,
            n => self.chords[half_bar % n],
        };
        let up = (rung % 12) as usize;
        let step = if up > 6 { 12 - up } else { up };
        let semitones = usize::from(chord[step % 3]) + 12 * (step / 3);
        2f32.powf(semitones as f32 / 12.0)
    }
}

include!(concat!(env!("OUT_DIR"), "/scores.rs"));
