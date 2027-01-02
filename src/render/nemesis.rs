//! What tells a nemesis from any other boss: a crest over its head, one feather for each
//! trait, and what it has to say as its room is entered.

use macroquad::prelude::draw_rectangle;
use nicolo_bros::game::nemesis::{Nemesis, Trait};
use nicolo_bros::game::{Boss, World, TICK};

use super::camera::View;
use super::hud::ui_scale;
use super::palette::{self, faded, Rgba};
use super::screens::BANNER_SECS;
use super::text::PixelFont;

/// The side of a square of the crest, px of the level.
const DOT: f32 = 4.0;
/// Between its words and the edge of their panel, in squares of the letters.
const MARGIN: f32 = 6.0;
const BAND: Rgba = [26, 28, 44, 255];
/// How high it sits over the boss's box, px of the level: clear of his spines.
const CREST_LIFT: f32 = 20.0;
/// How many letters are read in a second: the pace of subtitles for adults.
const READ_PER_SEC: f32 = 17.0;
/// At least this long, in seconds: somebody may be busy with the jump into the room.
const SPEECH_LEAST: f32 = 8.0;
/// Where they are, under the boss's name and over the fight, in px of a screen 720 high.
const SPEECH_TOP: f32 = 120.0;

/// How tall a trait's feather is, in squares, and its colour: height tells them apart too.
fn feather(what: &Trait) -> (usize, Rgba) {
    match what {
        Trait::Sly { .. } => (5, [120, 220, 255, 255]),
        Trait::Blunt { .. } => (2, [255, 120, 90, 255]),
        Trait::Patient { .. } => (4, [255, 214, 64, 255]),
        Trait::Guarded { .. } => (3, [150, 230, 120, 255]),
    }
}

/// The squares of the crest: column, height over the band, colour.
fn crest(nemesis: &Nemesis) -> Vec<(f32, f32, Rgba)> {
    let mut squares: Vec<_> = (0..7).map(|i| (i as f32 - 3.5, 0.0, BAND)).collect();
    let count = nemesis.traits().len() as f32;
    for (i, what) in nemesis.traits().iter().enumerate() {
        let (tall, colour) = feather(what);
        let column = (i as f32 - (count - 1.0) * 0.5) * 2.0 - 0.5;
        squares.extend((1..=tall).map(|row| (column, row as f32, colour)));
    }
    squares
}

/// How plain its words are, 0 to 1, `secs` after the room is entered: they wait for the name
/// of the room to go. Once somebody `fell` to it, what it says was the last time no longer is.
fn speech(lines: &[String], secs: f32, fell: bool) -> f32 {
    if fell || secs < BANNER_SECS {
        return 0.0;
    }
    (BANNER_SECS + speech_secs(lines) - secs).clamp(0.0, 1.0)
}

/// How long its words stay, in seconds: time to read them, and a last second to fade. The boss
/// may well wake before.
fn speech_secs(lines: &[String]) -> f32 {
    let letters: usize = lines.iter().map(|line| line.chars().count()).sum();
    (letters as f32 / READ_PER_SEC).max(SPEECH_LEAST) + 1.0
}

/// The lines as they are shown, `px` to a square, in a window `wide`: one that does not fit is
/// cut after its first sentence.
fn fitted(lines: &[String], px: f32, wide: f32) -> Vec<String> {
    let fits = |line: &str| PixelFont::width(line, px) + 2.0 * MARGIN * px <= wide;
    let cut = |line: &String| match line.split_once(". ") {
        Some((first, rest)) if !fits(line) => vec![format!("{first}."), rest.to_owned()],
        _ => vec![line.clone()],
    };
    let lines = lines.iter().map(|line| line.to_uppercase());
    lines.flat_map(|line| cut(&line)).collect()
}

pub fn draw(nemesis: &Nemesis, boss: &Boss, world: &World, view: &View, font: &PixelFont) {
    if boss.is_defeated() {
        return;
    }
    let (body, feet) = (boss.aabb(), boss.feet());
    for (column, row, colour) in crest(nemesis) {
        let (x, y) = (feet.x + column * DOT, body.top() - CREST_LIFT - row * DOT);
        let (x0, y0) = view.to_screen(x, y);
        let (x1, y1) = view.to_screen(x + DOT, y + DOT);
        draw_rectangle(x0, y0, x1 - x0, y1 - y0, faded(colour, 1.0));
    }
    let lines = nemesis.lines();
    let plain = speech(
        &lines,
        world.tick() as f32 * TICK,
        world.fell_to().is_some(),
    );
    if plain == 0.0 {
        return;
    }
    let u = ui_scale(view.screen_h);
    let px = (2.0 * u).round().max(1.0);
    let step = PixelFont::height(px) + 4.0 * px;
    let lines = fitted(&lines, px, view.screen_w);
    let widest = lines.iter().map(|line| PixelFont::width(line, px));
    let wide = widest.fold(0.0, f32::max) + 2.0 * MARGIN * px;
    let (cx, top) = (view.screen_w * 0.5, SPEECH_TOP * u);
    let tall = lines.len() as f32 * step + 4.0 * px;
    draw_rectangle(
        cx - wide * 0.5,
        top,
        wide,
        tall,
        faded(palette::PANEL, plain),
    );
    for (i, line) in lines.iter().enumerate() {
        let y = top + 4.0 * px + i as f32 * step;
        font.draw_centered_shadowed(line, cx, y, px, palette::TEXT, plain);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nicolo_bros::game::nemesis::{Fall, Foe};
    use nicolo_bros::game::BossKind;

    #[test]
    fn its_words_stay_long_enough_to_be_read_and_are_said_once() {
        let lines = grudge().lines();
        let speech = |secs, fell| speech(&lines, secs, fell);
        let end = BANNER_SECS + speech_secs(&lines);
        assert!((13.0..14.0).contains(&speech_secs(&lines)), "215 letters");
        assert_eq!(speech_secs(&lines[..1]), 9.0);
        assert_eq!(speech(0.0, false), 0.0, "under the name of the room");
        assert_eq!(speech(BANNER_SECS, false), 1.0);
        assert_eq!(speech(end - 1.0, false), 1.0);
        assert!(speech(end - 0.5, false) < 1.0);
        assert_eq!(speech(end + 1.0, false), 0.0);
        assert_eq!(speech(BANNER_SECS, true), 0.0);
    }

    /// The nemesis with most to say.
    fn grudge() -> Nemesis {
        let fall = Fall {
            to: Foe::Hedgehog,
            room: "The Two Storeys".into(),
            seen: 1000,
            air: 1000,
            ready: 10,
            dash: 10,
        };
        Nemesis::of(BossKind::Beetle, &vec![fall; 3]).unwrap()
    }

    #[test]
    fn a_feather_for_each_trait() {
        let nemesis = grudge();
        let columns: Vec<f32> = crest(&nemesis)
            .iter()
            .filter(|(_, row, _)| *row == 1.0)
            .map(|(column, ..)| *column)
            .collect();
        assert_eq!(columns, [-2.5, -0.5, 1.5]);
    }

    #[test]
    fn its_words_fit_the_window() {
        let lines = grudge().lines();
        for (w, h, cut) in [
            (720.0, 720.0, true),
            (800.0, 600.0, false),
            (1280.0, 720.0, false),
        ] {
            let px = (2.0 * ui_scale(h)).round().max(1.0);
            let shown = fitted(&lines, px, w);
            for line in &shown {
                let wide = PixelFont::width(line, px) + 2.0 * MARGIN * px;
                assert!(wide <= w, "{line}: {wide} in {w}");
            }
            assert_eq!(shown.join(" "), lines.join(" ").to_uppercase());
            assert_eq!(shown.len() > lines.len(), cut, "{w}");
        }
    }

    #[test]
    fn feathers_differ_in_height() {
        let traits = [
            Trait::Sly { air: 1 },
            Trait::Blunt { air: 1 },
            Trait::Patient { dash: 1 },
            Trait::Guarded {
                by: nicolo_bros::game::enemy::EnemyKind::Bat,
                times: 2,
            },
        ];
        let tall: std::collections::HashSet<_> = traits.iter().map(|t| feather(t).0).collect();
        assert_eq!(tall.len(), traits.len());
    }
}
