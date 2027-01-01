//! Every colour the game draws with.
//!
//! The pixel maps in [`super::art`] name their colours with one character
//! each; [`PALETTE`] says which. Colours used only by code (the sky, the
//! hills, text) are named constants below it. All of it is plain data, so it
//! is tested without a window.

use nicolo_bros::game::Theme;

/// A colour as red, green, blue and alpha bytes.
pub type Rgba = [u8; 4];

/// Builds an [`Rgba`]; reads better than an array in the tables below.
pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    [r, g, b, a]
}

/// The character every pixel map uses for "no pixel here".
pub const TRANSPARENT: char = '.';

/// The colour of each pixel-map character.
pub const PALETTE: &[(char, Rgba)] = &[
    // Shared
    ('k', rgba(26, 28, 44, 255)),    // outline: deep navy
    ('K', rgba(66, 72, 102, 255)),   // dark slate
    ('g', rgba(139, 147, 175, 255)), // mid grey
    ('W', rgba(196, 202, 219, 255)), // light grey
    ('w', rgba(250, 250, 245, 255)), // white
    // Hero: teal hooded coat, orange scarf, purple trousers
    ('t', rgba(56, 183, 168, 255)),  // teal
    ('T', rgba(30, 118, 116, 255)),  // dark teal
    ('h', rgba(140, 236, 214, 255)), // teal highlight
    ('s', rgba(250, 204, 164, 255)), // skin
    ('S', rgba(214, 146, 110, 255)), // skin shadow
    ('c', rgba(242, 120, 140, 255)), // cheek
    ('o', rgba(255, 148, 62, 255)),  // scarf orange
    ('O', rgba(200, 84, 34, 255)),   // scarf shadow
    ('p', rgba(98, 70, 160, 255)),   // trousers
    ('P', rgba(62, 42, 110, 255)),   // trousers shadow
    ('b', rgba(128, 76, 44, 255)),   // boots
    ('B', rgba(76, 42, 26, 255)),    // boot soles
    // Walker: a plum shell beetle with yellow spots
    ('v', rgba(150, 78, 200, 255)),  // shell
    ('V', rgba(90, 44, 136, 255)),   // shell shadow
    ('l', rgba(204, 160, 240, 255)), // shell highlight
    ('y', rgba(255, 214, 64, 255)),  // gold / spots
    ('Y', rgba(214, 150, 30, 255)),  // dark gold
    ('u', rgba(255, 246, 170, 255)), // pale gold highlight
    ('z', rgba(138, 88, 20, 255)),   // coin rim
    // Hopper: a red jelly on springs
    ('r', rgba(240, 66, 96, 255)),   // jelly red
    ('R', rgba(160, 26, 64, 255)),   // jelly shadow
    ('n', rgba(255, 164, 182, 255)), // jelly highlight
    // Lola's cat: black fur with a violet sheen ('n' is its nose)
    ('q', rgba(46, 40, 64, 255)),   // fur
    ('Q', rgba(92, 80, 130, 255)),  // sheen
    ('i', rgba(104, 122, 84, 255)), // eyes, resting
    // Ground: grass over dirt
    ('e', rgba(92, 196, 86, 255)),   // grass
    ('E', rgba(46, 136, 70, 255)),   // grass shadow
    ('f', rgba(170, 238, 110, 255)), // grass highlight
    ('d', rgba(186, 118, 64, 255)),  // dirt
    ('D', rgba(140, 82, 42, 255)),   // dirt shadow
    ('x', rgba(96, 52, 26, 255)),    // dark dirt
    ('a', rgba(222, 164, 104, 255)), // pebble
    // Bricks
    ('1', rgba(204, 88, 62, 255)),  // brick
    ('2', rgba(142, 50, 38, 255)),  // brick shadow
    ('3', rgba(240, 140, 96, 255)), // brick highlight
    ('4', rgba(84, 36, 30, 255)),   // mortar
    // One-way plank
    ('5', rgba(222, 166, 102, 255)), // wood
    ('6', rgba(170, 106, 58, 255)),  // wood shadow
    ('7', rgba(108, 62, 30, 255)),   // wood dark
    // Spikes
    ('8', rgba(200, 206, 222, 255)), // steel
    ('9', rgba(112, 122, 150, 255)), // steel shadow
    // Ice
    ('%', rgba(232, 250, 255, 255)), // ice, lit
    ('&', rgba(150, 214, 240, 255)), // ice
    ('$', rgba(92, 158, 206, 255)),  // ice shadow
    // The world map's water
    ('@', rgba(70, 140, 214, 255)),
    ('~', rgba(168, 216, 246, 255)),
];

/// The colour for a pixel-map character, or `None` for an unknown one.
/// [`TRANSPARENT`] is not in the palette: callers handle it first.
pub fn lookup(ch: char) -> Option<Rgba> {
    PALETTE
        .iter()
        .find(|(c, _)| *c == ch)
        .map(|(_, colour)| *colour)
}

/// The ground, bricks and planks of a world, where they differ from the
/// meadow's: the same pictures in other colours.
pub fn theme_lookup(theme: Theme) -> fn(char) -> Option<Rgba> {
    match theme {
        Theme::Meadow => lookup,
        Theme::Cave => cave_lookup,
        Theme::Glacier => glacier_lookup,
    }
}

fn cave_lookup(ch: char) -> Option<Rgba> {
    Some(match ch {
        // Glowing moss on violet rock.
        'f' => rgba(132, 232, 206, 255),
        'e' => rgba(54, 158, 150, 255),
        'E' => rgba(34, 104, 112, 255),
        'd' => rgba(92, 84, 128, 255),
        'D' => rgba(66, 58, 98, 255),
        'x' => rgba(42, 36, 68, 255),
        'a' => rgba(132, 122, 170, 255),
        // Cut stone.
        '1' => rgba(112, 118, 158, 255),
        '2' => rgba(72, 76, 112, 255),
        '3' => rgba(154, 160, 196, 255),
        '4' => rgba(42, 42, 68, 255),
        _ => return lookup(ch),
    })
}

fn glacier_lookup(ch: char) -> Option<Rgba> {
    Some(match ch {
        // Snow on blue rock.
        'f' => rgba(255, 255, 255, 255),
        'e' => rgba(236, 244, 252, 255),
        'E' => rgba(178, 204, 232, 255),
        'd' => rgba(108, 136, 178, 255),
        'D' => rgba(78, 104, 148, 255),
        'x' => rgba(50, 70, 112, 255),
        'a' => rgba(152, 178, 212, 255),
        // Blocks of packed snow.
        '1' => rgba(170, 200, 228, 255),
        '2' => rgba(118, 150, 190, 255),
        '3' => rgba(220, 236, 250, 255),
        '4' => rgba(72, 100, 146, 255),
        _ => return lookup(ch),
    })
}

/// A world's air: what is drawn behind its tiles.
#[derive(Clone, Copy, Debug)]
pub struct Scenery {
    pub sky_top: Rgba,
    pub sky_bottom: Rgba,
    pub far: Rgba,
    pub far_light: Rgba,
    pub near: Rgba,
    pub near_dark: Rgba,
    pub near_light: Rgba,
    pub clouds: bool,
    pub snow: bool,
    /// The map's ground, and its second shade.
    pub map: Rgba,
    pub map_dark: Rgba,
}

/// The scenery of `theme`.
pub fn scenery(theme: Theme) -> Scenery {
    match theme {
        Theme::Meadow => Scenery {
            sky_top: SKY_TOP,
            sky_bottom: SKY_BOTTOM,
            far: FAR_HILL,
            far_light: FAR_HILL_LIGHT,
            near: NEAR_HILL,
            near_dark: NEAR_HILL_DARK,
            near_light: NEAR_HILL_LIGHT,
            clouds: true,
            snow: false,
            map: rgba(118, 196, 104, 255),
            map_dark: rgba(102, 180, 94, 255),
        },
        Theme::Cave => Scenery {
            sky_top: rgba(30, 28, 54, 255),
            sky_bottom: rgba(74, 72, 116, 255),
            far: rgba(62, 62, 104, 255),
            far_light: rgba(80, 82, 128, 255),
            near: rgba(48, 46, 82, 255),
            near_dark: rgba(38, 36, 66, 255),
            near_light: rgba(66, 84, 116, 255),
            clouds: false,
            snow: false,
            map: rgba(82, 76, 118, 255),
            map_dark: rgba(72, 66, 106, 255),
        },
        Theme::Glacier => Scenery {
            sky_top: rgba(70, 98, 168, 255),
            sky_bottom: rgba(206, 224, 244, 255),
            far: rgba(146, 174, 214, 255),
            far_light: rgba(226, 238, 250, 255),
            near: rgba(176, 202, 230, 255),
            near_dark: rgba(132, 162, 202, 255),
            near_light: rgba(244, 250, 255, 255),
            clouds: true,
            snow: true,
            map: rgba(222, 234, 246, 255),
            map_dark: rgba(206, 222, 240, 255),
        },
    }
}

// Colours used by code rather than by pixel maps.

/// Sky gradient, top to bottom (drawn in bands for a pixel-art look).
pub const SKY_TOP: Rgba = rgba(64, 120, 214, 255);
pub const SKY_BOTTOM: Rgba = rgba(178, 226, 246, 255);
/// The title screen's sky, a warmer dusk.
pub const DUSK_TOP: Rgba = rgba(54, 52, 128, 255);
pub const DUSK_BOTTOM: Rgba = rgba(246, 160, 120, 255);

/// Far hills (slowest parallax layer): light and blue, hazy with distance.
pub const FAR_HILL: Rgba = rgba(126, 178, 214, 255);
pub const FAR_HILL_LIGHT: Rgba = rgba(156, 200, 228, 255);
/// Near hills: greener and darker, closer.
pub const NEAR_HILL: Rgba = rgba(76, 164, 120, 255);
pub const NEAR_HILL_DARK: Rgba = rgba(52, 128, 98, 255);
pub const NEAR_HILL_LIGHT: Rgba = rgba(110, 194, 128, 255);

/// Text and HUD.
pub const TEXT: Rgba = rgba(255, 255, 255, 255);
pub const TEXT_SHADOW: Rgba = rgba(26, 28, 44, 255);
pub const TEXT_GOLD: Rgba = rgba(255, 214, 64, 255);
pub const TEXT_DIM: Rgba = rgba(176, 186, 214, 255);
pub const TEXT_WARN: Rgba = rgba(255, 110, 110, 255);
pub const PANEL: Rgba = rgba(26, 28, 44, 200);

/// Converts to the 0..1 floats macroquad wants.
pub fn to_color(c: Rgba) -> macroquad::color::Color {
    macroquad::color::Color::from_rgba(c[0], c[1], c[2], c[3])
}

/// The same colour with its alpha scaled by `alpha` (0..1).
pub fn faded(c: Rgba, alpha: f32) -> macroquad::color::Color {
    let a = (f32::from(c[3]) * alpha.clamp(0.0, 1.0)).round() as u8;
    macroquad::color::Color::from_rgba(c[0], c[1], c[2], a)
}

/// Linear blend from `a` (t = 0) to `b` (t = 1), per channel.
pub fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    let mut out = [0u8; 4];
    for i in 0..4 {
        let v = f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t;
        out[i] = v.round() as u8;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_characters_are_unique_and_never_transparent() {
        for (i, (c, _)) in PALETTE.iter().enumerate() {
            assert_ne!(*c, TRANSPARENT, "'.' must stay transparent");
            let dupes = PALETTE.iter().skip(i + 1).filter(|(d, _)| d == c).count();
            assert_eq!(dupes, 0, "palette character {c:?} is defined twice");
        }
    }

    #[test]
    fn lookup_finds_known_and_rejects_unknown() {
        assert_eq!(lookup('k'), Some(rgba(26, 28, 44, 255)));
        assert_eq!(lookup('?'), None);
        assert_eq!(lookup(TRANSPARENT), None);
    }

    #[test]
    fn mix_hits_both_ends_and_clamps() {
        let a = rgba(0, 100, 200, 255);
        let b = rgba(100, 200, 0, 55);
        assert_eq!(mix(a, b, 0.0), a);
        assert_eq!(mix(a, b, 1.0), b);
        assert_eq!(mix(a, b, 0.5), rgba(50, 150, 100, 155));
        assert_eq!(mix(a, b, 7.0), b);
    }
}
