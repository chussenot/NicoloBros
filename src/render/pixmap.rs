//! Pixel maps: text pictures turned into RGBA bytes.
//!
//! Pure: no macroquad here, so the parsing is tested headless.
//! [`super::sprites`] uploads the result as textures.

use super::palette::{Rgba, TRANSPARENT};

/// An RGBA image in memory, row-major from the top-left, 4 bytes a pixel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PixelMap {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

/// Why a text picture could not be parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PixmapError {
    /// No rows, or rows with no characters.
    Empty,
    /// A row is not as wide as the first one.
    Ragged {
        row: usize,
        expected: usize,
        found: usize,
    },
    /// A character the palette does not know.
    UnknownColour { row: usize, col: usize, ch: char },
    /// Wider or taller than a texture may be (`u16`).
    TooLarge,
}

impl std::fmt::Display for PixmapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PixmapError::Empty => write!(f, "the picture has no pixels"),
            PixmapError::Ragged {
                row,
                expected,
                found,
            } => write!(f, "row {row} is {found} pixels wide, expected {expected}"),
            PixmapError::UnknownColour { row, col, ch } => {
                write!(f, "unknown colour {ch:?} at row {row}, column {col}")
            }
            PixmapError::TooLarge => write!(f, "the picture is too large for a texture"),
        }
    }
}

impl PixelMap {
    /// Parses rows of characters. [`TRANSPARENT`] is a clear pixel; every
    /// other character must be known to `colour_of`. Width is counted in
    /// characters, so any `char` can name a colour.
    pub fn parse(
        rows: &[&str],
        colour_of: impl Fn(char) -> Option<Rgba>,
    ) -> Result<PixelMap, PixmapError> {
        let width = rows.first().map_or(0, |row| row.chars().count());
        if width == 0 {
            return Err(PixmapError::Empty);
        }
        if width > usize::from(u16::MAX) || rows.len() > usize::from(u16::MAX) {
            return Err(PixmapError::TooLarge);
        }
        let mut rgba = Vec::with_capacity(width * rows.len() * 4);
        for (row_index, row) in rows.iter().enumerate() {
            let found = row.chars().count();
            if found != width {
                return Err(PixmapError::Ragged {
                    row: row_index,
                    expected: width,
                    found,
                });
            }
            for (col, ch) in row.chars().enumerate() {
                let colour = if ch == TRANSPARENT {
                    [0, 0, 0, 0]
                } else {
                    colour_of(ch).ok_or(PixmapError::UnknownColour {
                        row: row_index,
                        col,
                        ch,
                    })?
                };
                rgba.extend_from_slice(&colour);
            }
        }
        Ok(PixelMap {
            width,
            height: rows.len(),
            rgba,
        })
    }

    /// A picture computed pixel by pixel (for the procedural backgrounds).
    pub fn from_fn(
        width: usize,
        height: usize,
        mut pixel: impl FnMut(usize, usize) -> Rgba,
    ) -> Self {
        let mut rgba = Vec::with_capacity(width * height * 4);
        for y in 0..height {
            for x in 0..width {
                rgba.extend_from_slice(&pixel(x, y));
            }
        }
        PixelMap {
            width,
            height,
            rgba,
        }
    }

    /// A magenta and black checkerboard: what a broken picture is drawn as,
    /// so a mistake shows instead of stopping the game.
    pub fn placeholder(width: usize, height: usize) -> Self {
        Self::from_fn(width.max(1), height.max(1), |x, y| {
            if (x + y) % 2 == 0 {
                [255, 0, 255, 255]
            } else {
                [0, 0, 0, 255]
            }
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// The raw bytes, RGBA, top row first.
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// The colour at (`x`, `y`); clear outside the picture.
    #[cfg(test)]
    pub fn pixel(&self, x: usize, y: usize) -> Rgba {
        if x >= self.width || y >= self.height {
            return [0, 0, 0, 0];
        }
        let i = (y * self.width + x) * 4;
        [
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_colours(ch: char) -> Option<Rgba> {
        match ch {
            'a' => Some([10, 20, 30, 255]),
            'b' => Some([40, 50, 60, 255]),
            _ => None,
        }
    }

    #[test]
    fn parses_colours_and_transparency_row_major() {
        let map = PixelMap::parse(&["ab.", ".ba"], two_colours).expect("valid picture");
        assert_eq!((map.width(), map.height()), (3, 2));
        assert_eq!(map.rgba().len(), 3 * 2 * 4);
        assert_eq!(map.pixel(0, 0), [10, 20, 30, 255]);
        assert_eq!(map.pixel(1, 0), [40, 50, 60, 255]);
        assert_eq!(map.pixel(2, 0), [0, 0, 0, 0]);
        assert_eq!(map.pixel(0, 1), [0, 0, 0, 0]);
        assert_eq!(map.pixel(2, 1), [10, 20, 30, 255]);
        assert_eq!(map.pixel(9, 9), [0, 0, 0, 0], "outside is clear");
    }

    #[test]
    fn rejects_ragged_rows_with_their_index() {
        let err = PixelMap::parse(&["ab", "abb"], two_colours).unwrap_err();
        assert_eq!(
            err,
            PixmapError::Ragged {
                row: 1,
                expected: 2,
                found: 3
            }
        );
    }

    #[test]
    fn rejects_unknown_colours_with_their_position() {
        let err = PixelMap::parse(&["ab", "aZ"], two_colours).unwrap_err();
        assert_eq!(
            err,
            PixmapError::UnknownColour {
                row: 1,
                col: 1,
                ch: 'Z'
            }
        );
        assert!(err.to_string().contains("'Z'"));
    }

    #[test]
    fn rejects_empty_pictures() {
        assert_eq!(PixelMap::parse(&[], two_colours), Err(PixmapError::Empty));
        assert_eq!(PixelMap::parse(&[""], two_colours), Err(PixmapError::Empty));
    }

    #[test]
    fn counts_characters_not_bytes() {
        let wide = |ch: char| (ch == 'é').then_some([1, 2, 3, 4]);
        let map = PixelMap::parse(&["é.é"], wide).expect("valid picture");
        assert_eq!(map.width(), 3);
        assert_eq!(map.pixel(2, 0), [1, 2, 3, 4]);
    }

    #[test]
    fn from_fn_and_placeholder_fill_every_pixel() {
        let map = PixelMap::from_fn(4, 3, |x, y| [x as u8, y as u8, 0, 255]);
        assert_eq!(map.pixel(3, 2), [3, 2, 0, 255]);
        let p = PixelMap::placeholder(0, 0);
        assert_eq!((p.width(), p.height()), (1, 1));
        assert_eq!(p.pixel(0, 0), [255, 0, 255, 255]);
    }
}
