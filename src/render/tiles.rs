//! The level's tiles, culled to the view.

use macroquad::prelude::{draw_rectangle, WHITE};
use nicolo_bros::game::{Level, Tile, TILE};

use super::camera::View;
use super::palette::{to_color, Rgba};
use super::sprites::Sprites;

/// The dark edge drawn where ground meets open air at its side.
const EDGE: Rgba = [96, 52, 26, 255];
/// How wide that edge is, in world pixels (one art pixel).
const EDGE_W: f32 = 2.0;
/// How far below a grassy top the side edge starts.
const GRASS_DEPTH: f32 = 6.0;

/// Which of the two dirt fills a buried ground cell uses: fixed per cell, so
/// the ground does not visibly repeat and never flickers.
pub fn fill_variant(tx: i32, ty: i32) -> usize {
    let h = (tx as u32).wrapping_mul(73_856_093) ^ (ty as u32).wrapping_mul(19_349_663);
    ((h >> 3) & 1) as usize
}

/// Draws every tile the view can see.
pub fn draw(level: &Level, view: &View, sprites: &Sprites) {
    let (c0, c1, r0, r1) = view.visible_cells(TILE);
    for ty in r0.max(0)..=r1.min(level.height() - 1) {
        for tx in c0.max(0)..=c1.min(level.width() - 1) {
            draw_tile(level, view, sprites, tx, ty);
        }
    }
}

/// One tile, plus its side edges where ground meets air.
pub fn draw_tile(level: &Level, view: &View, sprites: &Sprites, tx: i32, ty: i32) {
    let tile = level.tile(tx, ty);
    let left = tx as f32 * TILE;
    let top = ty as f32 * TILE;
    let sprite = match tile {
        Tile::Air => return,
        Tile::Ground => {
            if level.tile(tx, ty - 1).is_solid() {
                &sprites.ground_fill[fill_variant(tx, ty)]
            } else {
                &sprites.ground_top
            }
        }
        Tile::Brick => &sprites.brick,
        Tile::OneWay => &sprites.one_way,
        Tile::Spikes => &sprites.spikes,
    };
    sprite.draw_world(view, left, top, false, WHITE);

    if tile == Tile::Ground {
        let grassy = !level.tile(tx, ty - 1).is_solid();
        let from = if grassy { top + GRASS_DEPTH } else { top };
        // The map's own sides are walls, not cliffs: no edge there.
        if tx > 0 && !level.tile(tx - 1, ty).is_solid() {
            edge(view, left, from, top + TILE);
        }
        if tx + 1 < level.width() && !level.tile(tx + 1, ty).is_solid() {
            edge(view, left + TILE - EDGE_W, from, top + TILE);
        }
    }
}

fn edge(view: &View, x: f32, y0: f32, y1: f32) {
    let (sx0, sy0) = view.to_screen(x, y0);
    let (sx1, sy1) = view.to_screen(x + EDGE_W, y1);
    draw_rectangle(sx0, sy0, sx1 - sx0, sy1 - sy0, to_color(EDGE));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_variant_is_stable_and_uses_both_fills() {
        assert_eq!(fill_variant(10, 17), fill_variant(10, 17));
        let ones = (0..200).filter(|x| fill_variant(*x, 17) == 1).count();
        assert!(ones > 40 && ones < 160, "both variants appear: {ones}");
        assert!(fill_variant(-5, -3) <= 1, "negative cells are fine");
    }
}
