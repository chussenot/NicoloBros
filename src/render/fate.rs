//! Chance, as it is seen: a dotted outline and the odds around what is not decided
//! yet, a bare tile once it is, and a nail in each corner of what is there to stay. A shape tells
//! each from the others, never a colour alone.

use macroquad::prelude::draw_rectangle;
use nicolo_bros::game::fate::ZoneState;
use nicolo_bros::game::level::{Tile, Zone};
use nicolo_bros::game::physics::Aabb;
use nicolo_bros::game::World;

use super::camera::View;
use super::hud::ui_scale;
use super::palette::{self, faded, Rgba};
use super::text::PixelFont;

/// A dot of the outline and the gap after it, px of the level.
const DOT: f32 = 4.0;
const STRIDE: f32 = 8.0;
/// The side of a nail's head, px of the level.
const NAIL: f32 = 8.0;
const OUTLINE: Rgba = [255, 255, 255, 255];
const NAIL_DARK: Rgba = [26, 28, 44, 255];
const NAIL_LIGHT: Rgba = [255, 214, 64, 255];

fn name(tile: Tile) -> &'static str {
    match tile {
        Tile::Air => "NOTHING",
        Tile::Ground => "GROUND",
        Tile::Brick => "BRICKS",
        Tile::OneWay => "PLANKS",
        Tile::Ice => "ICE",
        Tile::Spikes => "SPIKES",
        Tile::Spring => "SPRING",
        _ => unreachable!("no zone becomes this"),
    }
}

/// What is written over a zone: every outcome with its odds. Nothing once anchored,
/// when the odds no longer matter.
fn odds(zone: &Zone, state: ZoneState) -> Vec<String> {
    if matches!(state, ZoneState::Anchored(_)) {
        return Vec::new();
    }
    let line = |(tile, share): (Tile, u32)| {
        // What it is now.
        let mark = if state == ZoneState::Observed(tile) {
            ">"
        } else {
            ""
        };
        format!("{mark}{} {share}%", name(tile))
    };
    zone.table().shares().into_iter().map(line).collect()
}

/// The dots around `area`: top-left corners, in px of the level.
fn dots(area: &Aabb) -> Vec<(f32, f32)> {
    let along = |length: f32| (0..(length / STRIDE) as u32).map(|i| i as f32 * STRIDE + 2.0);
    let (right, bottom) = (area.right() - DOT, area.bottom() - DOT);
    let rows = along(area.w).flat_map(|d| [(area.x + d, area.y), (area.x + d, bottom)]);
    let sides = along(area.h).flat_map(|d| [(area.x, area.y + d), (right, area.y + d)]);
    rows.chain(sides).collect()
}

fn square(view: &View, x: f32, y: f32, side: f32, colour: Rgba, alpha: f32) {
    let (x0, y0) = view.to_screen(x, y);
    let (x1, y1) = view.to_screen(x + side, y + side);
    draw_rectangle(x0, y0, x1 - x0, y1 - y0, faded(colour, alpha));
}

/// Draws every zone's outline or nails, and its odds.
pub fn draw(world: &World, view: &View, font: &PixelFont) {
    let px = (2.0 * ui_scale(view.screen_h)).round().max(1.0);
    for (zone, &state) in world.level().zones().iter().zip(world.fate().zones()) {
        let area = zone.area();
        match state {
            // Something decided to be nothing keeps an outline, fainter.
            ZoneState::Unobserved | ZoneState::Observed(Tile::Air) => {
                let alpha = if state == ZoneState::Unobserved {
                    0.9
                } else {
                    0.35
                };
                for (x, y) in dots(&area) {
                    square(view, x, y, DOT, OUTLINE, alpha);
                }
            }
            ZoneState::Observed(_) => {}
            ZoneState::Anchored(_) => {
                for x in [area.x, area.right() - NAIL] {
                    for y in [area.y, area.bottom() - NAIL] {
                        square(view, x, y, NAIL, NAIL_DARK, 1.0);
                        square(view, x + 2.0, y + 2.0, NAIL - 4.0, NAIL_LIGHT, 1.0);
                    }
                }
            }
        }
        let lines = odds(zone, state);
        let step = PixelFont::height(px) + 2.0 * px;
        let (cx, top) = view.to_screen(area.center_x(), area.y);
        for (i, line) in lines.iter().enumerate() {
            let y = top - (lines.len() - i) as f32 * step - 4.0 * px;
            font.draw_centered_shadowed(line, cx, y, px, palette::TEXT, 1.0);
        }
    }
}

/// What the HUD says of a shake, dim when it would be refused; `None` in a level that
/// has no zone.
pub fn shake_hint(world: &World) -> Option<(String, Rgba)> {
    let colour = if world.can_shake() {
        palette::TEXT_GOLD
    } else {
        palette::TEXT_DIM
    };
    let price = world.fate().price();
    (!world.level().zones().is_empty()).then(|| (format!("R: SHAKE ×{price}"), colour))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nicolo_bros::game::{Game, Input, Level, World};

    const ROOM: &str =
        "................\n................\nP.........11....\n################\n1: = 3, ~ 2, . 1";

    #[test]
    fn the_odds_shown_are_the_table_of_the_draw() {
        let level = Level::parse(ROOM).unwrap();
        let zone = &level.zones()[0];
        let shown = odds(zone, ZoneState::Unobserved);
        assert_eq!(shown, ["PLANKS 50%", "SPRING 33%", "NOTHING 17%"]);
        let shown = odds(zone, ZoneState::Observed(Tile::Spring));
        assert_eq!(shown[1], ">SPRING 33%");
        assert!(odds(zone, ZoneState::Anchored(Tile::Spring)).is_empty());
    }

    #[test]
    fn dots_stay_inside_the_zone() {
        let area = Aabb::new(64.0, 32.0, 64.0, 32.0);
        let dots = dots(&area);
        assert_eq!(dots.len(), 24);
        for (x, y) in dots {
            assert!(x >= area.x && x + DOT <= area.right());
            assert!(y >= area.y && y + DOT <= area.bottom());
        }
    }

    /// A game of this map, a second after it starts, walking right.
    fn playing(map: &str) -> World {
        let mut game = Game::with_level(Level::parse(map).unwrap());
        for tick in 0..60 {
            game.step(&Input {
                start_pressed: tick == 0,
                right: true,
                ..Input::default()
            });
        }
        game.world().unwrap().clone()
    }

    #[test]
    fn a_price_shows_in_every_level_with_zones() {
        let price = |world: &World| format!("R: SHAKE ×{}", world.fate().price());
        let poor = playing(ROOM);
        let hint = shake_hint(&poor).unwrap();
        assert_eq!(hint, (price(&poor), palette::TEXT_DIM));
        let rich = playing(&ROOM.replace("P.....", "Poo..."));
        let hint = shake_hint(&rich).unwrap();
        assert_eq!(hint, (price(&rich), palette::TEXT_GOLD));
        let plain = playing("......\nP.....\n######");
        assert!(shake_hint(&plain).is_none());
    }
}
