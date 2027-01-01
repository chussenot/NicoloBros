//! Everything behind the tiles: a banded sky, drifting clouds, hazy far
//! mountains and rounded near hills. Each layer scrolls slower than the
//! world (parallax), so the level reads as the foreground.
//!
//! The mountain and hill pictures are generated at startup from sums of
//! waves whose periods divide the picture's width, so each tiles seamlessly.

use std::f32::consts::TAU;

use macroquad::prelude::draw_rectangle;
use nicolo_bros::game::{Theme, TILE};

use super::art::ART_PX;
use super::camera::View;
use super::palette::{self, mix, to_color, Rgba, Scenery};
use super::pixmap::PixelMap;
use super::sprites::{Sprite, Sprites};

/// Width of the generated layers, in art pixels.
pub const FAR_W: usize = 320;
pub const FAR_H: usize = 96;
pub const NEAR_W: usize = 256;
pub const NEAR_H: usize = 64;

/// How fast each layer scrolls relative to the world.
const CLOUD_PARALLAX: f32 = 0.12;
const FAR_PARALLAX: f32 = 0.25;
const NEAR_PARALLAX: f32 = 0.5;

/// World y of each layer's bottom edge, when the camera rests at the bottom
/// of the level ([`REST_TOP`]).
/// A level 18 tiles high.
const USUAL_HEIGHT: f32 = 18.0 * TILE;
const FAR_BASE_Y: f32 = 520.0;
const NEAR_BASE_Y: f32 = 556.0;
/// The view's top when the camera sits on the ground of an 18-row level.
const REST_TOP: f32 = 96.0;

/// The two generated hill layers of each theme.
pub struct Background {
    meadow: Layers,
    cave: Layers,
    glacier: Layers,
}

struct Layers {
    far: Sprite,
    near: Sprite,
}

impl Layers {
    fn load(theme: Theme) -> Self {
        let scenery = palette::scenery(theme);
        Self {
            far: Sprite::from_map(&far_mountains(&scenery)),
            near: Sprite::from_map(&near_hills(&scenery)),
        }
    }
}

impl Background {
    /// Generates and uploads the layers. Needs the window.
    pub fn load() -> Self {
        Self {
            meadow: Layers::load(Theme::Meadow),
            cave: Layers::load(Theme::Cave),
            glacier: Layers::load(Theme::Glacier),
        }
    }

    /// Draws sky, clouds, mountains, hills and snow for `view`. `secs` drives
    /// what drifts; `level_h` is how deep the level is, in world pixels: the
    /// hills stand at the foot of it. `sky` replaces the theme's own (top, bottom).
    pub fn draw(
        &self,
        sprites: &Sprites,
        view: &View,
        secs: f32,
        level_h: f32,
        theme: Theme,
        sky: Option<(Rgba, Rgba)>,
    ) {
        let scenery = palette::scenery(theme);
        let layers = match theme {
            Theme::Meadow => &self.meadow,
            Theme::Cave => &self.cave,
            Theme::Glacier => &self.glacier,
        };
        // The layers are placed for a level of the usual height.
        let view = &View {
            top: view.top - (level_h - USUAL_HEIGHT),
            ..*view
        };
        draw_sky(view, sky.unwrap_or((scenery.sky_top, scenery.sky_bottom)));
        if scenery.clouds {
            draw_clouds(sprites, view, secs);
        }
        self.draw_layer(&layers.far, view, FAR_PARALLAX, FAR_BASE_Y, scenery.far);
        self.draw_layer(
            &layers.near,
            view,
            NEAR_PARALLAX,
            NEAR_BASE_Y,
            scenery.near_dark,
        );
        if scenery.snow {
            draw_snow(view, secs);
        }
    }

    /// One repeating layer, its bottom at `base_y` (world) and the screen
    /// below it filled with `fill`, so pits show hillside rather than sky.
    fn draw_layer(&self, layer: &Sprite, view: &View, factor: f32, base_y: f32, fill: Rgba) {
        let art = ART_PX * view.zoom;
        let w = layer.w * art;
        let h = layer.h * art;
        // Vertical parallax: when the camera rises, the layer sinks less.
        let shifted_top = view.top * factor + REST_TOP * (1.0 - factor);
        let bottom = ((base_y - shifted_top) * view.zoom).round();
        let offset = (view.left * factor * view.zoom).rem_euclid(w);
        let mut x = -offset;
        while x < view.screen_w {
            layer.draw_screen_sized(x, bottom - h, w, h, to_color([255, 255, 255, 255]));
            x += w;
        }
        if bottom < view.screen_h {
            draw_rectangle(
                0.0,
                bottom,
                view.screen_w,
                view.screen_h - bottom,
                to_color(fill),
            );
        }
    }
}

/// The sky in flat bands from `top` to `bottom` colour.
pub fn draw_sky(view: &View, (top, bottom): (Rgba, Rgba)) {
    const BANDS: usize = 12;
    let band_h = (view.screen_h * 0.8 / BANDS as f32).ceil();
    for i in 0..BANDS {
        let colour = mix(top, bottom, i as f32 / (BANDS - 1) as f32);
        draw_rectangle(
            0.0,
            i as f32 * band_h,
            view.screen_w,
            band_h + 1.0,
            to_color(colour),
        );
    }
    let rest = BANDS as f32 * band_h;
    if rest < view.screen_h {
        draw_rectangle(
            0.0,
            rest,
            view.screen_w,
            view.screen_h - rest,
            to_color(bottom),
        );
    }
}

/// Clouds at fixed spots in a repeating strip, drifting slowly.
fn draw_clouds(sprites: &Sprites, view: &View, secs: f32) {
    // (x in the strip, y below the view's top in world px, big?)
    const CLOUDS: [(f32, f32, bool); 5] = [
        (60.0, 34.0, true),
        (430.0, 104.0, false),
        (760.0, 18.0, true),
        (1130.0, 128.0, false),
        (1420.0, 60.0, true),
    ];
    const STRIP: f32 = 1700.0;
    let scroll = view.left * CLOUD_PARALLAX + secs * 6.0;
    let first_strip = (scroll / STRIP).floor() - 1.0;
    let view_w = view.screen_w / view.zoom;
    for k in 0..4 {
        let strip_x = (first_strip + k as f32) * STRIP;
        for (cx, cy, big) in CLOUDS {
            let sprite = if big {
                &sprites.cloud_big
            } else {
                &sprites.cloud_small
            };
            let x = strip_x + cx - scroll;
            if x > view_w || x + sprite.w * ART_PX < 0.0 {
                continue;
            }
            let px = ART_PX * view.zoom;
            sprite.draw_screen(
                (x * view.zoom).round(),
                cy * view.zoom,
                px,
                to_color([255, 255, 255, 235]),
            );
        }
    }
}

/// Snow falling in front of the hills: each flake's path is a function of
/// time, so there is nothing to keep.
fn draw_snow(view: &View, secs: f32) {
    const FLAKES: u32 = 70;
    let size = (ART_PX * view.zoom).round().max(1.0);
    let (w, h) = (view.screen_w + size, view.screen_h + size);
    for i in 0..FLAKES {
        let seed = (i.wrapping_mul(2_654_435_761) >> 8) as f32 / (1u32 << 24) as f32;
        let depth = 0.4 + 0.6 * (i as f32 * 0.37).fract();
        let sway = (secs * 0.9 + i as f32).sin() * 14.0;
        let x = seed * w * 7.0 + (sway - view.left * depth * 0.6) * view.zoom;
        let y = (i as f32 * 0.618).fract() * h + secs * 46.0 * depth * view.zoom;
        let shade = (150.0 + 105.0 * depth) as u8;
        draw_rectangle(
            x.rem_euclid(w) - size,
            y.rem_euclid(h) - size,
            size,
            size,
            to_color([255, 255, 255, shade]),
        );
    }
}

/// `t` in 0..1 as a triangle wave in 0..1, peaking at 0.5.
fn triangle(t: f32) -> f32 {
    1.0 - 2.0 * (t.rem_euclid(1.0) - 0.5).abs()
}

/// Height of the far mountains at column `x`, in art pixels.
pub fn mountain_height(x: usize) -> f32 {
    let t = x as f32 / FAR_W as f32;
    30.0 + 34.0 * triangle(t * 2.0 + 0.15)
        + 18.0 * triangle(t * 5.0 + 0.6)
        + 6.0 * triangle(t * 11.0)
}

/// Height of the near hills at column `x`, in art pixels.
pub fn hill_height(x: usize) -> f32 {
    let t = x as f32 / NEAR_W as f32;
    28.0 + 14.0 * (TAU * t * 2.0).sin()
        + 8.0 * (TAU * t * 3.0 + 1.3).sin()
        + 3.0 * (TAU * t * 7.0).sin()
}

/// The far mountains: hazy, a lighter ridge line, light peaks and a
/// band of haze along the foot.
pub fn far_mountains(scenery: &Scenery) -> PixelMap {
    PixelMap::from_fn(FAR_W, FAR_H, |x, y| {
        let top = FAR_H as f32 - mountain_height(x).round();
        let y = y as f32;
        if y < top {
            [0, 0, 0, 0]
        } else if y < top + 2.0 || (y < top + 8.0 && top < 34.0) {
            scenery.far_light
        } else if y >= FAR_H as f32 - 16.0 {
            // Haze gathering at the foot of the range.
            mix(scenery.far, scenery.far_light, 0.4)
        } else {
            scenery.far
        }
    })
}

/// The near hills: rounded, a dark outline, a light rim and
/// scattered darker bushes.
pub fn near_hills(scenery: &Scenery) -> PixelMap {
    PixelMap::from_fn(NEAR_W, NEAR_H, |x, y| {
        let top = NEAR_H as f32 - hill_height(x).round();
        let y = y as f32;
        if y < top {
            [0, 0, 0, 0]
        } else if y < top + 1.0 {
            scenery.near_dark
        } else if y < top + 3.0 {
            scenery.near_light
        } else if (x * 7 + y as usize * 13).is_multiple_of(29)
            || (x * 7 + y as usize * 13 + 1).is_multiple_of(29)
        {
            scenery.near_dark
        } else {
            scenery.near
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_tile_seamlessly() {
        // The wave periods divide the width, so the column after the last
        // is the first again.
        assert!((mountain_height(0) - mountain_height(FAR_W)).abs() < 0.01);
        assert!((hill_height(0) - hill_height(NEAR_W)).abs() < 0.01);
    }

    #[test]
    fn layers_fit_their_pictures() {
        for x in 0..FAR_W {
            let h = mountain_height(x);
            assert!(h > 0.0 && h <= FAR_H as f32, "mountain {x}: {h}");
        }
        for x in 0..NEAR_W {
            let h = hill_height(x);
            assert!(h > 0.0 && h <= NEAR_H as f32, "hill {x}: {h}");
        }
    }

    #[test]
    fn generated_layers_are_opaque_at_the_bottom_and_clear_at_the_top() {
        let scenery = palette::scenery(Theme::Meadow);
        for map in [far_mountains(&scenery), near_hills(&scenery)] {
            for x in 0..map.width() {
                assert_eq!(map.pixel(x, map.height() - 1)[3], 255);
                assert_eq!(map.pixel(x, 0)[3], 0);
            }
        }
    }
}
