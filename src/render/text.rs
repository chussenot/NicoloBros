//! Drawing words with the pixel font in [`super::font`].

use macroquad::prelude::{
    draw_texture_ex, Color, DrawTextureParams, FilterMode, Rect, Texture2D, Vec2,
};

use super::font::{self, ADVANCE, GLYPH_H, GLYPH_W};
use super::palette::{faded, Rgba, TEXT_SHADOW};
use super::pixmap::PixelMap;

/// The font, uploaded as one texture.
pub struct PixelFont {
    texture: Texture2D,
}

impl PixelFont {
    /// Uploads the glyph atlas. A broken atlas (a typo in the glyph table,
    /// which the tests catch) draws as a placeholder rather than stopping
    /// the game.
    pub fn load() -> Self {
        let map = font::atlas().unwrap_or_else(|err| {
            eprintln!("font: {err}; drawing text as a placeholder");
            PixelMap::placeholder(font::GLYPHS.len() * ADVANCE, GLYPH_H)
        });
        let texture = Texture2D::from_rgba8(map.width() as u16, map.height() as u16, map.rgba());
        texture.set_filter(FilterMode::Nearest);
        Self { texture }
    }

    /// Width of `text` on screen when one font pixel is `px` screen pixels.
    pub fn width(text: &str, px: f32) -> f32 {
        font::text_width(text) as f32 * px
    }

    /// Height of a line on screen.
    pub fn height(px: f32) -> f32 {
        GLYPH_H as f32 * px
    }

    /// Draws `text` with its top-left corner at (`x`, `y`).
    pub fn draw(&self, text: &str, x: f32, y: f32, px: f32, colour: Color) {
        let x = x.round();
        let y = y.round();
        for (i, ch) in text.chars().enumerate() {
            if ch == ' ' {
                continue;
            }
            let source = Rect::new(
                (font::glyph_index(ch) * ADVANCE) as f32,
                0.0,
                GLYPH_W as f32,
                GLYPH_H as f32,
            );
            draw_texture_ex(
                &self.texture,
                x + (i * ADVANCE) as f32 * px,
                y,
                colour,
                DrawTextureParams {
                    dest_size: Some(Vec2::new(GLYPH_W as f32 * px, GLYPH_H as f32 * px)),
                    source: Some(source),
                    ..Default::default()
                },
            );
        }
    }

    /// Draws `text` over a dark drop shadow one font pixel down and right.
    pub fn draw_shadowed(&self, text: &str, x: f32, y: f32, px: f32, colour: Rgba, alpha: f32) {
        self.draw(text, x + px, y + px, px, faded(TEXT_SHADOW, alpha));
        self.draw(text, x, y, px, faded(colour, alpha));
    }

    /// [`PixelFont::draw_shadowed`], centred on `cx`.
    pub fn draw_centered_shadowed(
        &self,
        text: &str,
        cx: f32,
        y: f32,
        px: f32,
        colour: Rgba,
        alpha: f32,
    ) {
        let x = cx - Self::width(text, px) * 0.5;
        self.draw_shadowed(text, x, y, px, colour, alpha);
    }

    /// Draws `text` with a dark outline all round and a deeper shadow below:
    /// for titles.
    pub fn draw_outlined(&self, text: &str, x: f32, y: f32, px: f32, colour: Rgba, outline: Rgba) {
        let o = px.max(1.0);
        let dark = faded(outline, 1.0);
        self.draw(text, x, y + o * 2.0, px, dark);
        for (dx, dy) in [
            (-o, 0.0),
            (o, 0.0),
            (0.0, -o),
            (0.0, o),
            (-o, -o),
            (o, -o),
            (-o, o),
            (o, o),
        ] {
            self.draw(text, x + dx, y + dy, px, dark);
        }
        self.draw(text, x, y, px, faded(colour, 1.0));
    }
}
