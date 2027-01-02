//! Chance, as it is seen: a dotted outline and the odds around what is not decided
//! yet, a bare tile once it is, and a nail in each corner of what is there to stay. A shape tells
//! each from the others, never a colour alone. And Dice, with what they say.

use macroquad::prelude::draw_rectangle;
use nicolo_bros::game::dice::{Bet, BetState};
use nicolo_bros::game::fate::ZoneState;
use nicolo_bros::game::level::{Cell, Tile, Zone, TILE};
use nicolo_bros::game::physics::Aabb;
use nicolo_bros::game::World;

use super::camera::View;
use super::hud::{bar_height, ui_scale};
use super::palette::{self, faded, Rgba};
use super::sprites::Sprites;
use super::text::PixelFont;

/// A dot of the outline and the gap after it, px of the level.
const DOT: f32 = 4.0;
const STRIDE: f32 = 8.0;
/// The side of a nail's head, px of the level.
const NAIL: f32 = 8.0;
/// Dice speaks to whoever is this near, px.
const SPEECH_REACH: f32 = 400.0;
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
    let hud = bar_height(view.screen_h);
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
        let (_, bottom) = view.to_screen(area.center_x(), area.bottom());
        let first = first_line(top, bottom, lines.len() as f32 * step, 4.0 * px, hud);
        for (i, line) in lines.iter().enumerate() {
            let y = first + i as f32 * step;
            font.draw_centered_shadowed(line, cx, y, px, palette::TEXT, 1.0);
        }
    }
}

/// Where `tall` lines about a zone begin: over it, or under it where the bar of the HUD,
/// `hud` high, would hide them.
fn first_line(top: f32, bottom: f32, tall: f32, gap: f32, hud: f32) -> f32 {
    let over = top - tall - gap;
    if over < hud && bottom > 0.0 {
        bottom.max(hud) + gap
    } else {
        over
    }
}

/// What is written over a bet: its name, `stake > prize` and the odds, or how it went.
fn bet_lines(bet: Bet, state: BetState, coins: u32) -> Vec<String> {
    let name = match bet {
        Bet::Safe => "SAFE",
        Bet::Risk => "RISK",
        Bet::Double => "DOUBLE",
    };
    let went = match state {
        BetState::Open => {
            let terms = match bet.terms(coins) {
                // Before there is anything to double.
                None if bet == Bet::Double => "ALL>2× ALL".to_owned(),
                // The terms of a fixed bet do not depend on the purse.
                None => terms_text(bet.terms(u32::MAX)),
                some => terms_text(some),
            };
            return vec![name.to_owned(), terms, format!("{}%", bet.odds())];
        }
        BetState::Won => "WON",
        BetState::Lost => "LOST",
    };
    vec![name.to_owned(), went.to_owned()]
}

fn terms_text(terms: Option<(u32, u32)>) -> String {
    let (stake, prize) = terms.expect("enough coins for any bet");
    format!("{stake}>{prize}")
}

/// How rare it is that all three end like this: one time in so many.
fn one_in(won: bool) -> u32 {
    let odds = Bet::ALL.map(|bet| f64::from(if won { bet.odds() } else { 100 - bet.odds() }));
    (1.0 / odds.iter().map(|percent| percent / 100.0).product::<f64>()).round() as u32
}

/// What Dice has to say. All of it is true: numbers come from the bets themselves.
fn speech(bets: &[BetState; 3], coins: u32) -> String {
    let won = bets.iter().filter(|b| **b == BetState::Won).count();
    let lost = bets.iter().filter(|b| **b == BetState::Lost).count();
    match (won, lost) {
        (0, 0) => "COMPANY! STAND UNDER A BLOCK, JUMP STRAIGHT UP. OR DON'T!".to_owned(),
        (1, 0) => "YOU WON! I KNEW THE ODDS. NOT THE ANSWER.".to_owned(),
        (0, 1) => format!(
            "OH. THE SAFE ONE LOSES {} IN 100, TOO.",
            100 - Bet::Safe.odds()
        ),
        (3, 0) => format!("THREE OF THREE. ABOUT 1 IN {} DO. I COUNT.", one_in(true)),
        (0, 3) => format!(
            "NONE OF THREE. ABOUT 1 IN {}. COME BACK, I LIKE YOU.",
            one_in(false)
        ),
        _ if won + lost == 3 => format!("ALL PLAYED, AND {coins} COINS. WAS IT FUN?"),
        _ => format!("{won} WON, {lost} LOST. THE DICE FORGET. I DON'T."),
    }
}

/// Every bet's block, and what is written on it.
fn labels(world: &World) -> Vec<(Cell, Vec<String>)> {
    let bets = world.level().bet_cells().iter().zip(Bet::ALL);
    bets.zip(world.fate().bets())
        .map(|((cell, bet), &state)| (*cell, bet_lines(bet, state, world.coin_count())))
        .collect()
}

/// Draws Dice, what is written on their bets and, near them, what they say.
pub fn draw_dice(world: &World, view: &View, sprites: &Sprites, font: &PixelFont) {
    let Some(cell) = world.level().dice_cell() else {
        return;
    };
    let px = (2.0 * ui_scale(view.screen_h)).round().max(1.0);
    let step = PixelFont::height(px) + 2.0 * px;
    let feet = cell.floor();
    let blink = world.tick() % 300 < 14;
    let dice = &sprites.dice[usize::from(blink)];
    let (w, h) = dice.world_size();
    // A hop now and then: they are glad of the company.
    let hop = (world.tick() % 180) as f32 / 24.0;
    let hop = if hop < 1.0 {
        12.0 * hop * (1.0 - hop)
    } else {
        0.0
    };
    let white = faded([255, 255, 255, 255], 1.0);
    dice.draw_world(view, feet.x - w * 0.5, feet.y - h - hop, false, white);

    for (cell, lines) in labels(world) {
        let center = cell.center();
        let (cx, top) = view.to_screen(center.x, center.y - TILE * 0.5);
        for (i, line) in lines.iter().enumerate() {
            let y = top - (lines.len() - i) as f32 * step - 2.0 * px;
            font.draw_centered_shadowed(line, cx, y, px, palette::TEXT, 1.0);
        }
    }
    if (world.player().feet().x - feet.x).abs() < SPEECH_REACH {
        let text = speech(world.fate().bets(), world.coin_count());
        let (cx, y) = view.to_screen(feet.x, feet.y + TILE + 10.0);
        // All of it on the screen, whatever side Dice stands on.
        let half = PixelFont::width(&text, px) * 0.5 + 6.0 * px;
        let cx = cx.clamp(half, (view.screen_w - half).max(half));
        let (w, h) = (half * 2.0, PixelFont::height(px) + 8.0 * px);
        draw_rectangle(cx - half, y, w, h, faded(palette::PANEL, 1.0));
        font.draw_centered_shadowed(&text, cx, y + 4.0 * px, px, palette::TEXT, 1.0);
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
    fn the_hud_never_hides_the_odds() {
        assert_eq!(first_line(300.0, 340.0, 60.0, 8.0, 54.0), 232.0);
        assert_eq!(first_line(90.0, 130.0, 60.0, 8.0, 54.0), 138.0);
        assert_eq!(first_line(10.0, 50.0, 60.0, 8.0, 54.0), 62.0);
        assert_eq!(first_line(0.0, 48.0, 60.0, 8.0, 54.0), 62.0);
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

    #[test]
    fn a_block_shows_the_terms_and_the_odds_of_its_bet() {
        let open = |bet, coins| bet_lines(bet, BetState::Open, coins);
        assert_eq!(open(Bet::Safe, 0), ["SAFE", "2>3", "83%"]);
        assert_eq!(open(Bet::Risk, 50), ["RISK", "3>10", "33%"]);
        assert_eq!(open(Bet::Double, 0), ["DOUBLE", "ALL>2× ALL", "50%"]);
        assert_eq!(open(Bet::Double, 9), ["DOUBLE", "9>18", "50%"]);
        assert_eq!(bet_lines(Bet::Risk, BetState::Lost, 9), ["RISK", "LOST"]);
    }

    #[test]
    fn dice_says_what_the_tables_say() {
        use BetState::{Lost, Open, Won};
        let p = |bet: Bet| f64::from(bet.odds()) / 100.0;
        let all: f64 = Bet::ALL.map(p).iter().product();
        let none: f64 = Bet::ALL.map(|b| 1.0 - p(b)).iter().product();
        let said = speech(&[Won; 3], 9);
        assert!(
            said.contains(&format!("1 IN {:.0} DO", 1.0 / all)),
            "{said}"
        );
        let said = speech(&[Lost; 3], 9);
        assert!(said.contains(&format!("1 IN {:.0}.", 1.0 / none)), "{said}");
        assert!(speech(&[Lost, Open, Open], 9).contains("LOSES 17 IN 100"));
        assert!(speech(&[Lost, Won, Open], 9).starts_with("1 WON, 1 LOST"));
        assert!(speech(&[Lost, Won, Won], 9).contains("9 COINS"));
    }

    #[test]
    fn each_block_has_its_own_terms_over_it() {
        let world = World::new(Level::parse("$..$..$\nP.....D\n#######").unwrap());
        let labels = labels(&world);
        for ((cell, lines), (x, name)) in
            labels.iter().zip([(0, "SAFE"), (3, "RISK"), (6, "DOUBLE")])
        {
            assert_eq!((cell.x, lines[0].as_str()), (x, name));
        }
        assert_eq!(labels.len(), 3);
    }
}
