//! `--record DIR`: a run as files, a picture a frame and its sound, for a
//! trailer or to hear what the music did without a sound card.
//! `scripts/trailer.sh` joins them into a video.

use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use macroquad::prelude::get_screen_data;

/// The sound's rate, and how much of it goes with each 1/60 s frame.
pub const RATE: u32 = 44_100;
pub const FRAME: usize = RATE as usize / 60;

/// Writes `DIR/00001.png`, `DIR/00002.png`... and `DIR/sound.wav`.
pub struct Recorder {
    dir: PathBuf,
    sound: BufWriter<std::fs::File>,
    frames: u32,
}

impl Recorder {
    /// Makes the folder if need be.
    pub fn new(dir: &Path) -> std::io::Result<Self> {
        std::fs::create_dir_all(dir)?;
        let mut sound = BufWriter::new(std::fs::File::create(dir.join("sound.wav"))?);
        sound.write_all(&wav_header(0))?;
        Ok(Self {
            dir: dir.to_owned(),
            sound,
            frames: 0,
        })
    }

    /// Adds the frame on the screen and its stereo sound.
    pub fn frame(&mut self, sound: &[f32]) -> std::io::Result<()> {
        self.frames += 1;
        let path = self.dir.join(format!("{:05}.png", self.frames));
        get_screen_data().export_png(&path.to_string_lossy());
        for sample in sound {
            let s = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
            self.sound.write_all(&s.to_le_bytes())?;
        }
        Ok(())
    }

    /// Completes the sound file.
    pub fn finish(mut self) -> std::io::Result<()> {
        let bytes = self.frames * FRAME as u32 * 4;
        self.sound.seek(SeekFrom::Start(0))?;
        self.sound.write_all(&wav_header(bytes))?;
        self.sound.flush()
    }
}

/// The header of 16-bit stereo sound, `bytes` long.
fn wav_header(bytes: u32) -> [u8; 44] {
    let mut header = [0; 44];
    let mut at = 0;
    let mut put = |part: &[u8]| {
        header[at..at + part.len()].copy_from_slice(part);
        at += part.len();
    };
    put(b"RIFF");
    put(&(36 + bytes).to_le_bytes());
    put(b"WAVEfmt ");
    put(&16u32.to_le_bytes());
    put(&1u16.to_le_bytes());
    put(&2u16.to_le_bytes());
    put(&RATE.to_le_bytes());
    put(&(RATE * 4).to_le_bytes());
    put(&4u16.to_le_bytes());
    put(&16u16.to_le_bytes());
    put(b"data");
    put(&bytes.to_le_bytes());
    header
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_is_a_wav_header() {
        let header = wav_header(400);
        assert_eq!(&header[..4], b"RIFF");
        assert_eq!(&header[8..16], b"WAVEfmt ");
        assert_eq!(&header[36..40], b"data");
        assert_eq!(header[40..], 400u32.to_le_bytes());
        assert_eq!(FRAME * 60, RATE as usize, "whole samples a frame");
    }
}
