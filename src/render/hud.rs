//! The heads-up display: score, coins, lives, hearts, time left and sound.

use macroquad::prelude::{draw_rectangle, WHITE};
use nicolo_bros::game::nemesis::Nemesis;
use nicolo_bros::game::{boss::BOSS_HP, Boss, BossKind, World};

use super::art::ART_PX;
use super::camera::View;
use super::feel::Flight;
use super::palette::{self, faded, to_color, Rgba};
use super::sprites::Sprites;
use super::text::PixelFont;

/// The boss's name and the hits it has left, under the HUD while the fight is
/// on.
pub fn draw_boss(
    boss: &Boss,
    nemesis: Option<&Nemesis>,
    font: &PixelFont,
    screen_w: f32,
    screen_h: f32,
) {
    if !boss.is_fighting() {
        return;
    }
    let u = ui_scale(screen_h);
    let px = (2.0 * u).round().max(1.0);
    let name = match (nemesis, boss.kind()) {
        (Some(nemesis), _) => &nemesis.name().to_uppercase(),
        (None, BossKind::Beetle) => "THE BEETLE KING",
        (None, BossKind::Bat) => "THE BAT QUEEN",
        (None, BossKind::Hedgehog) => "THE KING OF SPINES",
    };
    let (cell_w, cell_h, gap) = (54.0 * u, 12.0 * u, 6.0 * u);
    let w = BOSS_HP as f32 * (cell_w + gap) - gap;
    let (left, top) = ((screen_w - w) * 0.5, 92.0 * u);
    let panel_w = w.max(PixelFont::width(name, px)) + 28.0 * u;
    draw_rectangle(
        (screen_w - panel_w) * 0.5,
        64.0 * u,
        panel_w,
        50.0 * u,
        to_color(palette::PANEL),
    );
    font.draw_centered_shadowed(name, screen_w * 0.5, 71.0 * u, px, palette::TEXT, 1.0);
    for i in 0..BOSS_HP {
        let colour = if i < boss.hp() {
            palette::TEXT_WARN
        } else {
            [66, 72, 102, 255]
        };
        let x = left + i as f32 * (cell_w + gap);
        draw_rectangle(x, top, cell_w, cell_h, to_color(colour));
    }
}

/// What the HUD shows about sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundStatus {
    pub muted: bool,
    /// No device (or built without sound): nothing can be heard.
    pub silent: bool,
    /// 0 to 1.
    pub volume: f32,
}

/// Seconds left under which the timer turns red, and then blinks.
const TIME_LOW: u32 = 60;
const TIME_CRITICAL: u32 = 20;

/// A number padded with zeros to `width` digits.
pub fn padded(value: u32, width: usize) -> String {
    format!("{value:0width$}")
}

/// How many of `bars` volume bars are lit at `volume` (0 to 1).
pub fn lit_bars(volume: f32, bars: usize) -> usize {
    if !volume.is_finite() {
        return 0;
    }
    ((volume.clamp(0.0, 1.0) * bars as f32) + 0.01).floor() as usize
}

/// The HUD scale: 1 at 720 px tall.
pub fn ui_scale(screen_h: f32) -> f32 {
    (screen_h / 720.0).max(0.5)
}

/// How tall the bar at the top is.
pub fn bar_height(screen_h: f32) -> f32 {
    (54.0 * ui_scale(screen_h)).round()
}

/// Where the coin counter's picture is, for coins that fly to it.
pub fn coin_spot(sprites: &Sprites, screen_h: f32) -> (f32, f32) {
    let u = ui_scale(screen_h);
    let px = (3.0 * u).round().max(1.0);
    let icon_px = (2.0 * u).round().max(1.0);
    let x = (20.0 * u).round() + PixelFont::width("SCORE ", px) + PixelFont::width("000000", px);
    (
        x + 36.0 * u + sprites.coin[0].w * icon_px * 0.5,
        (54.0 * u).round() * 0.5,
    )
}

/// Draws the coins on their way from the level to the counter.
pub fn draw_flights(flights: &[Flight], view: &View, sprites: &Sprites) {
    let (to_x, to_y) = coin_spot(sprites, view.screen_h);
    for flight in flights {
        let t = flight.progress();
        let (x, y) = view.to_screen(flight.x, flight.y);
        // A bow in the path, and a little smaller at the end.
        let bow = (t * std::f32::consts::PI).sin() * view.screen_h * 0.06;
        let coin = &sprites.coin[(t * 12.0) as usize % 3];
        let px = view.zoom * ART_PX * (1.0 - 0.35 * t);
        coin.draw_screen(
            x + (to_x - x) * t - coin.w * px * 0.5,
            y + (to_y - y) * t + bow - coin.h * px * 0.5,
            px,
            faded([255, 255, 255, 255], 0.9),
        );
    }
}

/// Draws a few words about the recording, in the corner nothing else uses.
pub fn draw_note(font: &PixelFont, note: &str, screen_h: f32) {
    let u = ui_scale(screen_h);
    let px = (2.0 * u).round().max(1.0);
    let pad = (8.0 * u).round();
    let (w, h) = (PixelFont::width(note, px), PixelFont::height(px));
    let y = screen_h - h - 3.0 * pad;
    let panel = to_color(palette::PANEL);
    draw_rectangle(pad, y - pad, w + 2.0 * pad, h + 2.0 * pad, panel);
    font.draw_shadowed(note, 2.0 * pad, y, px, palette::TEXT, 1.0);
}

/// Draws the HUD strip across the top of the screen.
pub fn draw(
    world: &World,
    sound: SoundStatus,
    sprites: &Sprites,
    font: &PixelFont,
    (screen_w, screen_h): (f32, f32),
    blink: bool,
    coin_bump: f32,
) {
    let u = ui_scale(screen_h);
    let bar_h = bar_height(screen_h);
    draw_rectangle(0.0, 0.0, screen_w, bar_h, to_color(palette::PANEL));
    draw_rectangle(
        0.0,
        bar_h,
        screen_w,
        (3.0 * u).round(),
        to_color([26, 28, 44, 120]),
    );

    let px = (3.0 * u).round().max(1.0);
    let text_y = ((bar_h - PixelFont::height(px)) * 0.5).round();
    let mid = bar_h * 0.5;
    let mut x = (20.0 * u).round();

    // Score.
    font.draw_shadowed("SCORE", x, text_y, px, palette::TEXT_DIM, 1.0);
    x += PixelFont::width("SCORE ", px);
    font.draw_shadowed(&padded(world.score(), 6), x, text_y, px, palette::TEXT, 1.0);
    x += PixelFont::width("000000", px) + 36.0 * u;

    // Coins.
    let icon_px = (2.0 * u).round().max(1.0);
    let coin = &sprites.coin[0];
    // It swells as a coin flies in.
    let swell = icon_px * (1.0 + 0.45 * coin_bump);
    let middle = x + coin.w * icon_px * 0.5;
    coin.draw_screen(
        middle - coin.w * swell * 0.5,
        mid - coin.h * swell * 0.5,
        swell,
        WHITE,
    );
    x += coin.w * icon_px + 6.0 * u;
    let coins = format!("×{}", padded(world.coin_count(), 2));
    font.draw_shadowed(&coins, x, text_y, px, palette::TEXT_GOLD, 1.0);
    x += PixelFont::width(&coins, px) + 36.0 * u;

    // Lives.
    let life_px = (3.0 * u).round().max(1.0);
    let life = &sprites.life;
    life.draw_screen(x, mid - life.h * life_px * 0.5, life_px, WHITE);
    x += life.w * life_px + 6.0 * u;
    let lives = format!("×{}", world.lives());
    font.draw_shadowed(&lives, x, text_y, px, palette::TEXT, 1.0);
    x += PixelFont::width(&lives, px) + 36.0 * u;

    // Hearts.
    for i in 0..world.max_hearts() {
        let heart = if i < world.hearts() {
            &sprites.heart_full
        } else {
            &sprites.heart_empty
        };
        heart.draw_screen(x, mid - heart.h * life_px * 0.5, life_px, WHITE);
        x += heart.w * life_px + 4.0 * u;
    }

    if let Some((hint, colour)) = super::fate::shake_hint(world) {
        let (small, y) = ((2.0 * u).round().max(1.0), bar_h + 14.0 * u);
        font.draw_shadowed(&hint, 20.0 * u, y, small, colour, 1.0);
    }

    let hint_x = x + 24.0 * u;

    // Sound, at the right edge.
    let right = screen_w - 20.0 * u;
    let bars = 5;
    let bar_w = (4.0 * u).round().max(1.0);
    let gap = (3.0 * u).round().max(1.0);
    let bars_w = bars as f32 * (bar_w + gap) - gap;
    let bars_x = right - bars_w;
    let lit = if sound.muted || sound.silent {
        0
    } else {
        lit_bars(sound.volume, bars)
    };
    for i in 0..bars {
        let h = ((6.0 + 3.0 * i as f32) * u).round();
        let colour: Rgba = if i < lit {
            palette::TEXT
        } else {
            [96, 104, 136, 255]
        };
        draw_rectangle(
            bars_x + i as f32 * (bar_w + gap),
            mid + 9.0 * u - h,
            bar_w,
            h,
            to_color(colour),
        );
    }
    let speaker = if sound.muted || sound.silent {
        &sprites.speaker_off
    } else {
        &sprites.speaker_on
    };
    let speaker_x = bars_x - speaker.w * life_px - 8.0 * u;
    speaker.draw_screen(speaker_x, mid - speaker.h * life_px * 0.5, life_px, WHITE);
    let label = if sound.muted {
        "MUTE"
    } else if sound.silent {
        "NO SOUND"
    } else {
        ""
    };
    let mut time_right = speaker_x - 28.0 * u;
    let small = (2.0 * u).round().max(1.0);
    let lx = speaker_x - 10.0 * u - PixelFont::width(label, small);
    let time_w = PixelFont::width("TIME 000", px);
    // The speaker is crossed out already: in a narrow window the hearts come first.
    if !label.is_empty() && lx - 24.0 * u - time_w > x {
        let ly = mid - PixelFont::height(small) * 0.5;
        font.draw_shadowed(label, lx, ly, small, palette::TEXT_DIM, 1.0);
        time_right = lx - 24.0 * u;
    }

    // Time, left of the sound.
    let secs = world.time_left_secs();
    let time = padded(secs, 3);
    let time_x = time_right - PixelFont::width(&time, px);
    let colour = if secs <= TIME_LOW {
        palette::TEXT_WARN
    } else {
        palette::TEXT
    };
    let visible = !(secs <= TIME_CRITICAL && blink);
    if visible {
        font.draw_shadowed(&time, time_x, text_y, px, colour, 1.0);
    }
    let label_x = time_x - PixelFont::width("TIME ", px);
    font.draw_shadowed("TIME", label_x, text_y, px, palette::TEXT_DIM, 1.0);

    // The other hero: the key, dim while a switch would be refused. Left out of a
    // narrow window.
    if let Some(partner) = world.partner().filter(|_| !world.has_two_players()) {
        let small = (2.0 * u).round().max(1.0);
        let name = partner.character().name().to_uppercase();
        let waits = if world.partner_waits() { " WAITS" } else { "" };
        let text = format!("Q {name}{waits}");
        let colour = if world.can_switch() {
            palette::TEXT
        } else {
            palette::TEXT_DIM
        };
        if hint_x + PixelFont::width(&text, small) < label_x {
            let y = mid - PixelFont::height(small) * 0.5;
            font.draw_shadowed(&text, hint_x, y, small, colour, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_zero_padded() {
        assert_eq!(padded(1230, 6), "001230");
        assert_eq!(padded(7, 2), "07");
        assert_eq!(padded(1_234_567, 6), "1234567", "never truncated");
    }

    #[test]
    fn volume_lights_bars_in_fifths() {
        assert_eq!(lit_bars(0.0, 5), 0);
        assert_eq!(lit_bars(0.2, 5), 1);
        assert_eq!(lit_bars(0.8, 5), 4);
        assert_eq!(lit_bars(0.7999999, 5), 4, "rounding error still lights it");
        assert_eq!(lit_bars(1.0, 5), 5);
        assert_eq!(lit_bars(3.0, 5), 5);
        assert_eq!(lit_bars(f32::NAN, 5), 0);
    }

    #[test]
    fn ui_scale_follows_the_window_height() {
        assert_eq!(ui_scale(720.0), 1.0);
        assert_eq!(ui_scale(1440.0), 2.0);
        assert_eq!(ui_scale(100.0), 0.5);
    }
}
