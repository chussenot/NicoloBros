//! A 5 x 7 pixel font, so every word on screen matches the pixel art.
//!
//! Pure data and layout: [`atlas`] lays the glyphs side by side in one
//! [`PixelMap`] (white on clear, tinted when drawn), and [`glyph_index`] and
//! [`text_width`] say where a character is and how wide a string is.
//! [`super::text`] draws with it.

use super::pixmap::{PixelMap, PixmapError};

/// Glyph width and height, in font pixels.
pub const GLYPH_W: usize = 5;
pub const GLYPH_H: usize = 7;
/// Horizontal distance from one glyph to the next (one pixel of space).
pub const ADVANCE: usize = GLYPH_W + 1;

/// Every glyph. Lower-case letters draw as capitals; anything else unknown
/// draws as `?`.
pub const GLYPHS: &[(char, [&str; GLYPH_H])] = &[
    (
        ' ',
        [
            ".....", ".....", ".....", ".....", ".....", ".....", ".....",
        ],
    ),
    (
        'A',
        [
            ".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#",
        ],
    ),
    (
        'B',
        [
            "####.", "#...#", "#...#", "####.", "#...#", "#...#", "####.",
        ],
    ),
    (
        'C',
        [
            ".###.", "#...#", "#....", "#....", "#....", "#...#", ".###.",
        ],
    ),
    (
        'D',
        [
            "####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####.",
        ],
    ),
    (
        'E',
        [
            "#####", "#....", "#....", "####.", "#....", "#....", "#####",
        ],
    ),
    (
        'F',
        [
            "#####", "#....", "#....", "####.", "#....", "#....", "#....",
        ],
    ),
    (
        'G',
        [
            ".###.", "#...#", "#....", "#.###", "#...#", "#...#", ".####",
        ],
    ),
    (
        'H',
        [
            "#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#",
        ],
    ),
    (
        'I',
        [
            ".###.", "..#..", "..#..", "..#..", "..#..", "..#..", ".###.",
        ],
    ),
    (
        'J',
        [
            "..###", "...#.", "...#.", "...#.", "#..#.", "#..#.", ".##..",
        ],
    ),
    (
        'K',
        [
            "#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#",
        ],
    ),
    (
        'L',
        [
            "#....", "#....", "#....", "#....", "#....", "#....", "#####",
        ],
    ),
    (
        'M',
        [
            "#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#",
        ],
    ),
    (
        'N',
        [
            "#...#", "#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#",
        ],
    ),
    (
        'O',
        [
            ".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###.",
        ],
    ),
    (
        'P',
        [
            "####.", "#...#", "#...#", "####.", "#....", "#....", "#....",
        ],
    ),
    (
        'Q',
        [
            ".###.", "#...#", "#...#", "#...#", "#.#.#", "#..#.", ".##.#",
        ],
    ),
    (
        'R',
        [
            "####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#",
        ],
    ),
    (
        'S',
        [
            ".####", "#....", "#....", ".###.", "....#", "....#", "####.",
        ],
    ),
    (
        'T',
        [
            "#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..",
        ],
    ),
    (
        'U',
        [
            "#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###.",
        ],
    ),
    (
        'V',
        [
            "#...#", "#...#", "#...#", "#...#", "#...#", ".#.#.", "..#..",
        ],
    ),
    (
        'W',
        [
            "#...#", "#...#", "#...#", "#.#.#", "#.#.#", "#.#.#", ".#.#.",
        ],
    ),
    (
        'X',
        [
            "#...#", "#...#", ".#.#.", "..#..", ".#.#.", "#...#", "#...#",
        ],
    ),
    (
        'Y',
        [
            "#...#", "#...#", ".#.#.", "..#..", "..#..", "..#..", "..#..",
        ],
    ),
    (
        'Z',
        [
            "#####", "....#", "...#.", "..#..", ".#...", "#....", "#####",
        ],
    ),
    (
        '0',
        [
            ".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###.",
        ],
    ),
    (
        '1',
        [
            "..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###.",
        ],
    ),
    (
        '2',
        [
            ".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####",
        ],
    ),
    (
        '3',
        [
            "#####", "...#.", "..#..", "...#.", "....#", "#...#", ".###.",
        ],
    ),
    (
        '4',
        [
            "...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#.",
        ],
    ),
    (
        '5',
        [
            "#####", "#....", "####.", "....#", "....#", "#...#", ".###.",
        ],
    ),
    (
        '6',
        [
            "..##.", ".#...", "#....", "####.", "#...#", "#...#", ".###.",
        ],
    ),
    (
        '7',
        [
            "#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#...",
        ],
    ),
    (
        '8',
        [
            ".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###.",
        ],
    ),
    (
        '9',
        [
            ".###.", "#...#", "#...#", ".####", "....#", "...#.", ".##..",
        ],
    ),
    (
        '.',
        [
            ".....", ".....", ".....", ".....", ".....", ".##..", ".##..",
        ],
    ),
    (
        ',',
        [
            ".....", ".....", ".....", ".....", ".##..", "..#..", ".#...",
        ],
    ),
    (
        ':',
        [
            ".....", ".##..", ".##..", ".....", ".##..", ".##..", ".....",
        ],
    ),
    (
        '!',
        [
            "..#..", "..#..", "..#..", "..#..", "..#..", ".....", "..#..",
        ],
    ),
    (
        '?',
        [
            ".###.", "#...#", "....#", "...#.", "..#..", ".....", "..#..",
        ],
    ),
    (
        '-',
        [
            ".....", ".....", ".....", "#####", ".....", ".....", ".....",
        ],
    ),
    (
        '+',
        [
            ".....", "..#..", "..#..", "#####", "..#..", "..#..", ".....",
        ],
    ),
    (
        '=',
        [
            ".....", ".....", "#####", ".....", "#####", ".....", ".....",
        ],
    ),
    (
        '/',
        [
            "....#", "....#", "...#.", "..#..", ".#...", "#....", "#....",
        ],
    ),
    (
        '\'',
        [
            "..#..", "..#..", ".#...", ".....", ".....", ".....", ".....",
        ],
    ),
    (
        '(',
        [
            "...#.", "..#..", ".#...", ".#...", ".#...", "..#..", "...#.",
        ],
    ),
    (
        ')',
        [
            ".#...", "..#..", "...#.", "...#.", "...#.", "..#..", ".#...",
        ],
    ),
    (
        '%',
        [
            "##..#", "##..#", "...#.", "..#..", ".#...", "#..##", "#..##",
        ],
    ),
    (
        '<',
        [
            "...#.", "..#..", ".#...", "#....", ".#...", "..#..", "...#.",
        ],
    ),
    (
        '>',
        [
            ".#...", "..#..", "...#.", "....#", "...#.", "..#..", ".#...",
        ],
    ),
    (
        '*',
        [
            ".....", "..#..", "#.#.#", ".###.", "#.#.#", "..#..", ".....",
        ],
    ),
    (
        '×',
        [
            ".....", ".....", "#...#", ".#.#.", "..#..", ".#.#.", "#...#",
        ],
    ),
];

/// Where `ch` is in [`GLYPHS`] (and so in the atlas).
pub fn glyph_index(ch: char) -> usize {
    let wanted = ch.to_ascii_uppercase();
    GLYPHS
        .iter()
        .position(|(c, _)| *c == wanted)
        .or_else(|| GLYPHS.iter().position(|(c, _)| *c == '?'))
        .unwrap_or(0)
}

/// The width of `text` in font pixels: glyphs and the gaps between them,
/// without a trailing gap.
pub fn text_width(text: &str) -> usize {
    let n = text.chars().count();
    if n == 0 {
        0
    } else {
        n * ADVANCE - 1
    }
}

/// All glyphs side by side, `ADVANCE` pixels apart, white on clear.
pub fn atlas() -> Result<PixelMap, PixmapError> {
    let mut rows: Vec<String> = vec![String::new(); GLYPH_H];
    for (_, glyph) in GLYPHS {
        for (row, line) in rows.iter_mut().zip(glyph.iter()) {
            row.push_str(line);
            row.push('.');
        }
    }
    let refs: Vec<&str> = rows.iter().map(String::as_str).collect();
    PixelMap::parse(&refs, |ch| (ch == '#').then_some([255, 255, 255, 255]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glyph_is_five_by_seven_of_hash_and_dot() {
        for (ch, glyph) in GLYPHS {
            for row in glyph {
                assert_eq!(row.chars().count(), GLYPH_W, "glyph {ch:?} row {row:?}");
                assert!(
                    row.chars().all(|c| c == '#' || c == '.'),
                    "glyph {ch:?} row {row:?}"
                );
            }
        }
    }

    #[test]
    fn glyphs_are_unique_and_cover_letters_and_digits() {
        for (i, (ch, _)) in GLYPHS.iter().enumerate() {
            assert!(
                GLYPHS.iter().skip(i + 1).all(|(c, _)| c != ch),
                "glyph {ch:?} is defined twice"
            );
        }
        for ch in ('A'..='Z').chain('0'..='9') {
            assert_eq!(GLYPHS[glyph_index(ch)].0, ch, "missing glyph {ch:?}");
        }
    }

    #[test]
    fn lower_case_draws_as_capitals_and_unknown_as_question_mark() {
        assert_eq!(glyph_index('a'), glyph_index('A'));
        assert_eq!(GLYPHS[glyph_index('~')].0, '?');
    }

    #[test]
    fn width_counts_gaps_between_glyphs_only() {
        assert_eq!(text_width(""), 0);
        assert_eq!(text_width("A"), 5);
        assert_eq!(text_width("AB"), 11);
        assert_eq!(text_width("×3"), 11, "counted in characters, not bytes");
    }

    #[test]
    fn atlas_places_each_glyph_at_its_index() {
        let atlas = atlas().expect("the font parses");
        assert_eq!(atlas.width(), GLYPHS.len() * ADVANCE);
        assert_eq!(atlas.height(), GLYPH_H);
        // 'T' has a full top row and a lone centre column below it.
        let t = glyph_index('T') * ADVANCE;
        for x in 0..GLYPH_W {
            assert_eq!(atlas.pixel(t + x, 0)[3], 255);
        }
        assert_eq!(atlas.pixel(t + 2, 6)[3], 255);
        assert_eq!(atlas.pixel(t, 6)[3], 0);
        // The spacing column after each glyph is clear.
        assert_eq!(atlas.pixel(t + GLYPH_W, 0)[3], 0);
    }
}
