//! The level's tiles, culled to the view.

use macroquad::prelude::draw_rectangle;
use nicolo_bros::game::{Cell, Level, Player, Tile, World, TILE};

use super::camera::View;
use super::palette::{faded, theme_lookup, Rgba};
use super::sprites::Sprites;

/// The palette character of the dark edge drawn where ground meets open air
/// at its side.
const EDGE: char = 'x';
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

/// The lamps under a moving platform's ends, in world pixels.
const LAMP: Rgba = [255, 214, 64, 255];
const LAMP_W: f32 = 8.0;
const LAMP_H: f32 = 6.0;
const LAMP_TOP: f32 = 12.0;

/// How see-through a false wall is with the player in it.
const INSIDE_ALPHA: f32 = 0.3;
/// A false wall opens up this far around the player, in tiles.
const INSIDE_REACH: i32 = 9;

/// The false walls somebody is in: a cell of each, as `draw` takes them.
pub fn inside(world: &World) -> Vec<Cell> {
    let within = |hero| hidden_around(world.level(), hero);
    world.played().filter_map(within).collect()
}

fn hidden_around(level: &Level, player: &Player) -> Option<Cell> {
    let body = player.aabb();
    let (cols, rows) = (body.tile_cols(), body.tile_rows());
    (rows.0..=rows.1)
        .flat_map(|y| (cols.0..=cols.1).map(move |x| Cell::new(x, y)))
        .find(|c| level.tile(c.x, c.y) == Tile::Hidden)
}

/// Draws every tile the view can see. `inside` are the false walls to
/// see through.
pub fn draw(level: &Level, view: &View, sprites: &Sprites, inside: &[Cell]) {
    let (c0, c1, r0, r1) = view.visible_cells(TILE);
    for ty in r0.max(0)..=r1.min(level.height() - 1) {
        for tx in c0.max(0)..=c1.min(level.width() - 1) {
            let near =
                |c: &Cell| (c.x - tx).abs() <= INSIDE_REACH && (c.y - ty).abs() <= INSIDE_REACH;
            let see_through = level.tile(tx, ty) == Tile::Hidden && inside.iter().any(near);
            let alpha = if see_through { INSIDE_ALPHA } else { 1.0 };
            draw_tile(level, view, sprites, tx, ty, alpha);
        }
    }
}

/// Draws the plates, and the moving platforms: planks, with a light under each end to tell them
/// from the ones that stay.
pub fn draw_moving(world: &World, view: &View, sprites: &Sprites) {
    let plank = &sprites.tiles(world.level().rules().theme).one_way;
    let white = faded([255, 255, 255, 255], 1.0);
    let (c0, c1, r0, r1) = view.visible_cells(TILE);
    for cell in (r0..=r1).flat_map(|y| (c0..=c1).map(move |x| Cell::new(x, y))) {
        if world.level().tile(cell.x, cell.y) == Tile::Plate {
            let pressed = world.is_pressed(cell);
            let plate = if pressed {
                &sprites.plate_down
            } else {
                &sprites.plate
            };
            let (x, y) = (cell.x as f32 * TILE, cell.y as f32 * TILE);
            plate.draw_world(view, x, y, false, white);
        }
    }
    for (platform, at) in world.platforms() {
        for i in 0..platform.width() {
            plank.draw_world(view, at.x + i as f32 * TILE, at.y, false, white);
        }
        let right = at.x + platform.width() as f32 * TILE - LAMP_W;
        for x in [at.x, right] {
            let (x0, y0) = view.to_screen(x, at.y + LAMP_TOP);
            let (x1, y1) = view.to_screen(x + LAMP_W, at.y + LAMP_TOP + LAMP_H);
            draw_rectangle(x0, y0, x1 - x0, y1 - y0, faded(LAMP, 1.0));
        }
    }
}

/// One tile, plus its side edges where ground meets air.
fn draw_tile(level: &Level, view: &View, sprites: &Sprites, tx: i32, ty: i32, alpha: f32) {
    let tile = level.tile(tx, ty);
    let set = sprites.tiles(level.rules().theme);
    let left = tx as f32 * TILE;
    let top = ty as f32 * TILE;
    // A false wall is drawn as what stands next to it.
    let brick = tile == Tile::Brick
        || tile == Tile::Hidden
            && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(dx, dy)| level.tile(tx + dx, ty + dy) == Tile::Brick);
    let sprite = match tile {
        Tile::Air => return,
        _ if brick => &set.brick,
        Tile::Ground | Tile::Hidden | Tile::Brick => {
            if level.tile(tx, ty - 1).looks_solid() {
                &set.ground_fill[fill_variant(tx, ty)]
            } else {
                &set.ground_top
            }
        }
        Tile::Ice => &sprites.ice,
        Tile::Spring => &sprites.spring,
        Tile::Cracked => &sprites.cracked,
        Tile::Bet => &sprites.bet,
        Tile::Gate => &sprites.gate,
        // Drawn up into the wall: its foot still shows.
        Tile::GateOpen if level.tile(tx, ty - 1) != Tile::GateOpen => &sprites.gate_open,
        Tile::GateOpen => return,
        // `draw_moving`: whether it is down depends on the heroes.
        Tile::Plate => return,
        Tile::OneWay => &set.one_way,
        Tile::Spikes => &sprites.spikes,
    };
    let white = faded([255, 255, 255, 255], alpha);
    sprite.draw_world(view, left, top, false, white);

    if matches!(tile, Tile::Ground | Tile::Hidden) && !brick {
        let edge_colour = theme_lookup(level.rules().theme)(EDGE).unwrap_or([0, 0, 0, 255]);
        let grassy = !level.tile(tx, ty - 1).looks_solid();
        let from = if grassy { top + GRASS_DEPTH } else { top };
        // The map's own sides are walls, not cliffs: no edge there.
        if tx > 0 && !level.tile(tx - 1, ty).looks_solid() {
            edge(view, left, from, top + TILE, edge_colour, alpha);
        }
        if tx + 1 < level.width() && !level.tile(tx + 1, ty).looks_solid() {
            edge(
                view,
                left + TILE - EDGE_W,
                from,
                top + TILE,
                edge_colour,
                alpha,
            );
        }
    }
}

fn edge(view: &View, x: f32, y0: f32, y1: f32, colour: Rgba, alpha: f32) {
    let (sx0, sy0) = view.to_screen(x, y0);
    let (sx1, sy1) = view.to_screen(x + EDGE_W, y1);
    draw_rectangle(sx0, sy0, sx1 - sx0, sy1 - sy0, faded(colour, alpha));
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

    #[test]
    fn a_false_wall_opens_around_whoever_is_in_it() {
        use nicolo_bros::game::{Character, Game, Input, Pad, Party};
        let map = "................\nP....%%%%.......\n################";
        let mut game = Game::with_level(Level::parse(map).unwrap());
        game.set_party(Party::two_players(Character::Nico));
        game.step(&Input {
            start_pressed: true,
            ..Input::default()
        });
        assert!(inside(game.world().unwrap()).is_empty());
        for _ in 0..110 {
            game.step(&Input {
                second: Pad {
                    right: true,
                    ..Pad::NONE
                },
                ..Input::default()
            });
        }
        assert_eq!(inside(game.world().unwrap()).len(), 1);
    }
}
