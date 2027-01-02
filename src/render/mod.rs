//! The macroquad frontend: everything that draws, plus the keyboard mapping,
//! the frame loop's state and the command line that drive it.
//!
//! The simulation (`nicolo_bros::game`) and the sound (`nicolo_bros::audio`)
//! live in the library; this module only reads the game, feeds it input and
//! hands its events to the sound and to visual feedback.
//!
//! - Pure, unit-tested logic: [`camera`] (follow, dead zone, clamping,
//!   world-to-screen), [`input`] (key edges reach exactly one step),
//!   [`timestep`] (the fixed-step accumulator), [`particles`] (feedback
//!   state), [`debris`] (Rapier bodies), [`pixmap`] and [`font`] (pixel art and glyphs as data),
//!   [`cli`] (flags), [`save`] (the save file), and [`app`]'s frame update.
//! - Drawing, which only reads: [`background`], [`tiles`], [`entities`],
//!   [`hud`], [`screens`], [`overworld`] (the world map), [`text`], [`sprites`].
//! - Data: [`palette`], [`art`] and [`world_art`], the original pixel art as text.

pub mod app;
pub mod art;
pub mod atmosphere;
pub mod background;
pub mod camera;
pub mod cli;
pub mod debris;
pub mod entities;
pub mod fate;
pub mod feel;
pub mod font;
pub mod hud;
pub mod input;
pub mod lights;
pub mod nemesis;
pub mod overworld;
pub mod palette;
pub mod particles;
pub mod pixmap;
pub mod recorder;
pub mod save;
pub mod screens;
pub mod signs;
pub mod sprites;
pub mod stage;
pub mod text;
pub mod tiles;
pub mod timestep;
pub mod world_art;

/// Everything uploaded to the GPU at startup.
pub struct Graphics {
    pub sprites: sprites::Sprites,
    pub font: text::PixelFont,
    pub background: background::Background,
    pub stage: stage::Stage,
}

impl Graphics {
    /// Builds every texture. Needs the window (a GL context).
    pub fn load() -> Self {
        Self {
            sprites: sprites::Sprites::load(),
            font: text::PixelFont::load(),
            background: background::Background::load(),
            stage: stage::Stage::load(),
        }
    }
}
