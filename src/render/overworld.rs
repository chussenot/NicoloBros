//! The world map: terrain, paths, places, and the hero walking between them.
//! Reads the [`Journey`]; changes nothing.

use macroquad::prelude::{draw_rectangle, Color, WHITE};
use nicolo_bros::game::{Cell, Character, Journey, NodeKind, Theme, TILE};

use super::camera::View;
use super::entities::cycle;
use super::hud::{padded, ui_scale};
use super::palette::{self, faded, to_color, Rgba};
use super::screens::blink;
use super::sprites::{HeroSprites, Sprite, Sprites};
use super::text::PixelFont;

/// Seconds a path that just opened takes to draw itself.
const OPEN_SECS: f32 = 1.2;
const PATH: Rgba = [244, 222, 168, 255];
const PATH_RIM: Rgba = [120, 84, 52, 255];
const PATH_SHUT: Rgba = [60, 62, 84, 90];

/// The width the bars are laid out for, in pixels at 720p.
const BAR_W: f32 = 1020.0;
/// However small the window, the map has a size.
const MIN_ZOOM: f32 = 0.1;

/// How many of a path's `n` steps show, `secs` after it opened.
pub fn steps_shown(n: usize, secs: f32, just_opened: bool) -> usize {
    if !just_opened {
        return n;
    }
    ((secs / OPEN_SECS).clamp(0.0, 1.0) * n as f32).round() as usize
}

/// Draws the map of the world the hero is in. `facing_left` is the way the
/// hero last walked.
pub fn draw(
    journey: &Journey,
    facing_left: bool,
    sprites: &Sprites,
    font: &PixelFont,
    secs: f32,
    w: f32,
    h: f32,
) {
    let (world, index) = journey.world();
    let map = &world.map;
    // The top bar's texts need this much width to stay apart.
    let u = ui_scale(h).min(w / BAR_W);
    let (top_bar, low_bar) = ((54.0 * u).round(), (70.0 * u).round());
    // The whole map, centred between the bars.
    let (map_w, map_h) = (map.width() as f32 * TILE, map.height() as f32 * TILE);
    let zoom = (w / map_w)
        .min((h - top_bar - low_bar) / map_h)
        .max(MIN_ZOOM);
    let view = View {
        left: -(w / zoom - map_w) * 0.5,
        top: -((h - top_bar - low_bar) / zoom - map_h) * 0.5 - top_bar / zoom,
        zoom,
        screen_w: w,
        screen_h: h,
    };

    draw_ground(journey, sprites, &view, w, h);

    let is_star = |node: usize| map.nodes()[node].kind == NodeKind::Level("star".to_owned());
    let reached = |node: usize| {
        let mut edges = map.edges().iter().enumerate();
        edges.any(|(e, edge)| edge.ends.contains(&node) && journey.is_open(e))
    };
    let shown_secs = journey.map_ticks() as f32 / 120.0;
    for (i, edge) in map.edges().iter().enumerate() {
        let open = journey.is_open(i);
        // A secret path is a secret until it opens, and so is the star's.
        let to_star = edge.ends.iter().any(|n| is_star(*n) && !reached(*n));
        if (edge.secret || to_star) && !open {
            continue;
        }
        draw_path(&edge.cells, &view, PATH_SHUT, None);
        if open {
            let mut cells = edge.cells.clone();
            // It grows from the level that opened it.
            if edge.ends[1] == journey.node() {
                cells.reverse();
            }
            let shown = steps_shown(cells.len(), shown_secs, journey.just_opened(i));
            cells.truncate(shown);
            draw_path(&cells, &view, PATH, Some(PATH_RIM));
        }
    }
    for (i, node) in map.nodes().iter().enumerate() {
        let (star, reached) = (is_star(i), reached(i));
        let (x, y) = centre(node.cell);
        let pictures = &sprites.map;
        let sprite = match &node.kind {
            NodeKind::Start | NodeKind::Exit => &pictures.gate,
            // Nobody knows of it yet.
            NodeKind::Level(_) if star && !reached => continue,
            NodeKind::Level(_) if star => &pictures.star,
            NodeKind::Level(_) if journey.is_cleared(i) => &pictures.done,
            NodeKind::Level(_) if reached => &pictures.open,
            NodeKind::Level(_) => &pictures.shut,
        };
        let lift = if star { (secs * 3.0).sin() * 2.0 } else { 0.0 };
        // A star still to be won is pale.
        let tint = if star && !journey.is_cleared(i) {
            to_color([190, 200, 235, 255])
        } else {
            WHITE
        };
        centred(sprite, &view, x, y + lift, tint);
    }

    draw_hero(journey, facing_left, sprites, &view, secs);

    // The bars.
    for (y, bar) in [(0.0, top_bar), (h - low_bar, low_bar)] {
        draw_rectangle(0.0, y, w, bar, to_color([26, 28, 44, 235]));
    }
    let px = (3.0 * u).floor().max(1.0);
    let small = (2.0 * u).round().max(1.0);
    let text_y = ((top_bar - PixelFont::height(px)) * 0.5).round();
    let title = format!("WORLD {}   {}", index + 1, world.name.to_uppercase());
    font.draw_shadowed(&title, 20.0 * u, text_y, px, palette::TEXT, 1.0);
    let progress = journey.progress();
    let carry = progress.carry();
    let score = format!("SCORE {}", padded(carry.score, 6));
    let mut x = w - 20.0 * u - PixelFont::width(&score, px);
    font.draw_shadowed(&score, x, text_y, px, palette::TEXT, 1.0);
    let coins = format!("×{}", padded(carry.coins, 2));
    x -= PixelFont::width(&coins, px) + 30.0 * u;
    font.draw_shadowed(&coins, x, text_y, px, palette::TEXT_GOLD, 1.0);
    let coin = &sprites.coin[0];
    x -= coin.w * small + 6.0 * u;
    coin.draw_screen(x, (top_bar - coin.h * small) * 0.5, small, WHITE);
    let lives = format!("×{}", carry.lives);
    x -= PixelFont::width(&lives, px) + 30.0 * u;
    font.draw_shadowed(&lives, x, text_y, px, palette::TEXT, 1.0);
    let life = &sprites.life;
    x -= life.w * px + 6.0 * u;
    life.draw_screen(x, (top_bar - life.h * px) * 0.5, px, WHITE);

    let y = h - low_bar + 12.0 * u;
    if let Some(level) = journey.level_here() {
        let name = format!(
            "{}-{}   {}",
            index + 1,
            level.id.to_uppercase(),
            level.name.to_uppercase()
        );
        font.draw_centered_shadowed(&name, w * 0.5, y, px, palette::TEXT_GOLD, 1.0);
        if blink(secs, 1.0) {
            let (text, y) = ("ENTER: PLAY", y + 30.0 * u);
            font.draw_centered_shadowed(text, w * 0.5, y, small, palette::TEXT, 1.0);
        }
    } else {
        let text = "ARROWS: WALK    ENTER: PLAY    ESC: TITLE";
        font.draw_centered_shadowed(text, w * 0.5, y + 12.0 * u, small, palette::TEXT_DIM, 1.0);
    }
}

fn centre(cell: Cell) -> (f32, f32) {
    ((cell.x as f32 + 0.5) * TILE, (cell.y as f32 + 0.5) * TILE)
}

fn centred(sprite: &Sprite, view: &View, x: f32, y: f32, tint: Color) {
    let (w, h) = sprite.world_size();
    sprite.draw_world(view, x - w * 0.5, y - h * 0.5, false, tint);
}

/// The land, chequered so it does not look flat, and its scenery.
fn draw_ground(journey: &Journey, sprites: &Sprites, view: &View, w: f32, h: f32) {
    let (world, _) = journey.world();
    let map = &world.map;
    let scenery = palette::scenery(world.theme);
    draw_rectangle(0.0, 0.0, w, h, to_color(scenery.map));
    let (c0, c1, r0, r1) = view.visible_cells(TILE);
    for y in r0..=r1 {
        for x in c0..=c1 {
            let cell = Cell::new(x, y);
            if (x + y) % 2 == 0 {
                let (x0, y0) = view.to_screen(x as f32 * TILE, y as f32 * TILE);
                let (x1, y1) = view.to_screen((x + 1) as f32 * TILE, (y + 1) as f32 * TILE);
                draw_rectangle(x0, y0, x1 - x0, y1 - y0, to_color(scenery.map_dark));
            }
            let sprite = match map.at(cell) {
                't' => &sprites.map.tree,
                'm' => &sprites.map.peak,
                'w' => &sprites.map.water,
                _ => continue,
            };
            let tint = match (map.at(cell), world.theme) {
                ('w', _) | (_, Theme::Meadow) => WHITE,
                // Dim and mossy below ground, frosted on the glacier.
                (_, Theme::Cave) => to_color([150, 150, 230, 255]),
                (_, Theme::Glacier) => to_color([190, 225, 255, 255]),
            };
            sprite.draw_world(view, x as f32 * TILE, y as f32 * TILE, false, tint);
        }
    }
}

/// A path through the middle of `cells`, rimmed if `rim` is given.
fn draw_path(cells: &[Cell], view: &View, colour: Rgba, rim: Option<Rgba>) {
    let layer = |half: f32, colour: Rgba| {
        for pair in cells.windows(2) {
            let ((ax, ay), (bx, by)) = (centre(pair[0]), centre(pair[1]));
            let (x0, y0) = view.to_screen(ax.min(bx) - half, ay.min(by) - half);
            let (x1, y1) = view.to_screen(ax.max(bx) + half, ay.max(by) + half);
            draw_rectangle(x0, y0, x1 - x0, y1 - y0, to_color(colour));
        }
    };
    match rim {
        Some(rim) => {
            layer(7.0, rim);
            layer(5.0, colour);
        }
        // Shut: stepping stones. Translucent pieces must not overlap.
        None => {
            for cell in cells {
                let (x, y) = centre(*cell);
                let (x0, y0) = view.to_screen(x - 5.0, y - 5.0);
                let size = view.scale(10.0);
                draw_rectangle(x0, y0, size, size, to_color(colour));
            }
        }
    }
}

fn draw_hero(journey: &Journey, facing_left: bool, sprites: &Sprites, view: &View, secs: f32) {
    let ((cx, cy), _) = journey.hero();
    let (x, y) = ((cx + 0.5) * TILE, (cy + 0.5) * TILE + 6.0);
    let tick = (secs * 120.0) as u64;
    let party = journey.progress().party();
    let walking = journey.is_walking();
    fn pose(hero: &HeroSprites, walking: bool, tick: u64) -> &Sprite {
        if walking {
            &hero.walk[cycle(tick, 9, 4, 0)]
        } else {
            &hero.idle[cycle(tick, 40, 2, 0)]
        }
    }
    let sprite = pose(HeroSprites::of(sprites, party.lead), walking, tick);
    let behind = if facing_left { 1.0 } else { -1.0 };
    let (sx, sy) = view.to_screen(x - 12.0, y - 3.0);
    draw_rectangle(
        sx,
        sy,
        view.scale(24.0),
        view.scale(5.0),
        faded([10, 12, 30, 255], 0.3),
    );
    if party.both || party.lead == Character::Lola {
        let cat = if walking {
            &sprites.cat_ready.run[cycle(tick, 8, 2, 0)]
        } else {
            &sprites.cat_ready.sit
        };
        cat.draw_at_feet(
            view,
            x + behind * if party.both { 44.0 } else { 26.0 },
            y,
            facing_left,
            WHITE,
        );
    }
    if party.both {
        let other = pose(HeroSprites::of(sprites, party.lead.other()), walking, tick);
        other.draw_at_feet(view, x + behind * 22.0, y, facing_left, WHITE);
    }
    sprite.draw_at_feet(view, x, y, facing_left, WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::font;
    use nicolo_bros::game::Campaign;

    #[test]
    fn a_new_path_draws_itself_and_an_old_one_is_there() {
        assert_eq!(steps_shown(8, 0.0, false), 8);
        assert_eq!(steps_shown(8, 0.0, true), 0);
        assert_eq!(steps_shown(8, OPEN_SECS * 0.5, true), 4);
        assert_eq!(steps_shown(8, 60.0, true), 8);
    }

    #[test]
    fn every_name_can_be_written() {
        for world in Campaign::shipped().worlds {
            let names = world.levels.iter().map(|l| &l.name).chain([&world.name]);
            for name in names {
                let missing: Vec<char> = name
                    .to_uppercase()
                    .chars()
                    .filter(|c| font::GLYPHS[font::glyph_index(*c)].0 != *c)
                    .collect();
                assert!(missing.is_empty(), "{name}: no glyph for {missing:?}");
            }
        }
    }
}
