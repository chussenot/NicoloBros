//! Menus and overlays: the title, pause, victory and game-over screens.
//! They read the game and draw; the keys they mention are handled in
//! [`super::input`].

use macroquad::prelude::{draw_rectangle, WHITE};
use nicolo_bros::game::journey::Archive;
use nicolo_bros::game::{Character, Exit, Outcome, Party, Run, World, TICK};

use super::hud::{padded, ui_scale};
use super::palette::{self, faded, to_color, Rgba};
use super::sprites::{HeroSprites, Sprites};
use super::text::PixelFont;

/// What the title screen needs besides the backdrop.
pub struct TitleInfo {
    pub high_score: u32,
    /// Who was picked for the run.
    pub party: Party,
    /// There is a game to go on with.
    pub under_way: bool,
    /// Seconds since the program started (animation).
    pub secs: f32,
    /// Past fate runs, where there is a save for them.
    pub archive: Option<Archive>,
    /// The save cannot be used: nothing will be kept.
    pub unsaved: bool,
}

/// How far a counter shows `total`, `secs` into a `duration`-second tally.
pub fn tally(total: u32, secs: f32, duration: f32) -> u32 {
    if !secs.is_finite() || duration <= 0.0 {
        return total;
    }
    let t = (secs / duration).clamp(0.0, 1.0);
    (total as f32 * t).round() as u32
}

/// On for half of every `period` seconds.
pub fn blink(secs: f32, period: f32) -> bool {
    period > 0.0 && (secs / period).rem_euclid(1.0) < 0.5
}

/// Darkens the whole screen.
fn dim(w: f32, h: f32, alpha: f32) {
    draw_rectangle(0.0, 0.0, w, h, faded([12, 14, 34, 255], alpha));
}

/// A framed panel centred on (`cx`, `cy`).
fn panel(cx: f32, cy: f32, w: f32, h: f32, u: f32) {
    let x = (cx - w * 0.5).round();
    let y = (cy - h * 0.5).round();
    let border = (4.0 * u).round().max(1.0);
    draw_rectangle(
        x - border,
        y - border,
        w + border * 2.0,
        h + border * 2.0,
        to_color([236, 226, 206, 255]),
    );
    draw_rectangle(x, y, w, h, to_color([30, 32, 58, 240]));
    draw_rectangle(x, y + h - border, w, border, to_color([20, 22, 40, 255]));
}

/// Left free at each side of a panel, px of a window 720 high.
const MARGIN: f32 = 12.0;

/// `px`, or less where `text` would be wider than `wide`. Not rounded: letters a little uneven
/// are easier to read than letters half as tall.
fn fitting(text: &str, px: f32, wide: f32) -> f32 {
    px.min(wide / PixelFont::width(text, 1.0).max(1.0))
}

/// A line of text centred on `cx`, the middle of the window, and inside it.
fn centred(font: &PixelFont, text: &str, cx: f32, y: f32, px: f32, colour: Rgba) {
    let px = fitting(text, px, 2.0 * (cx - MARGIN));
    font.draw_centered_shadowed(text, cx, y, px, colour, 1.0);
}

const UNSAVED: &str = "THE SAVE IS FROM A LATER GAME, OR CANNOT BE READ: NOTHING WILL BE KEPT";

/// The title: logo, the cast, the prompt and the controls, over the level
/// scrolling past (drawn by the caller).
pub fn draw_title(font: &PixelFont, sprites: &Sprites, info: &TitleInfo, w: f32, h: f32) {
    let u = ui_scale(h);
    let cx = w * 0.5;
    dim(w, h, 0.25);

    // Logo: two colours, each letter bobbing a little out of step.
    let px = (10.0 * u).round();
    let logo = "NICOLO BROS";
    let logo_w = PixelFont::width(logo, px);
    let mut x = cx - logo_w * 0.5;
    let top = (110.0 * u).round();
    for (i, ch) in logo.chars().enumerate() {
        let bob = ((info.secs * 3.0 + i as f32 * 0.55).sin() * px * 0.6).round();
        let colour = if i < 6 {
            palette::TEXT_GOLD
        } else {
            [96, 232, 210, 255]
        };
        font.draw_outlined(
            &ch.to_string(),
            x,
            top + bob,
            px,
            colour,
            palette::TEXT_SHADOW,
        );
        x += 6.0 * px;
    }
    let tag_px = (3.0 * u).round();
    centred(
        font,
        "A TINY ADVENTURE IN PIXELS",
        cx,
        top + 7.0 * px + 34.0 * u,
        tag_px,
        palette::TEXT,
    );

    // The cast, standing on a line.
    let cast_px = (5.0 * u).round();
    let ground = (440.0 * u).round();
    let tick = (info.secs * 120.0) as u64;
    let hero =
        &HeroSprites::of(sprites, info.party.lead).walk[super::entities::cycle(tick, 10, 4, 0)];
    let walker = &sprites.walker[super::entities::cycle(tick, 14, 2, 0)];
    let hopper = if super::entities::cycle(tick, 50, 3, 0) == 1 {
        &sprites.hopper_crouch
    } else {
        &sprites.hopper_idle
    };
    let coin = &sprites.coin[[0, 1, 2, 1][super::entities::cycle(tick, 8, 4, 0)]];
    let spacing = 130.0 * u;
    let items = [hero, coin, walker, hopper];
    let start = cx - spacing * 1.5;
    for (i, sprite) in items.iter().enumerate() {
        let sx = start + spacing * i as f32 - sprite.w * cast_px * 0.5;
        let lift = if i == 1 { 10.0 * cast_px * 0.4 } else { 0.0 };
        sprite.draw_screen(sx, ground - sprite.h * cast_px - lift, cast_px, WHITE);
    }
    // The heroes in a row, and the line under all of them.
    let mut behind = start - 18.0 * cast_px;
    let line_from = if info.party.both { 230.0 } else { 90.0 } * u;
    if info.party.both {
        let other = HeroSprites::of(sprites, info.party.lead.other());
        let other = &other.walk[super::entities::cycle(tick, 10, 4, 5)];
        let sx = behind - other.w * cast_px * 0.5;
        other.draw_screen(sx, ground - other.h * cast_px, cast_px, WHITE);
        behind -= 18.0 * cast_px;
    }
    if info.party.both || info.party.lead == Character::Lola {
        // At her heels, as in play.
        let cat = &sprites.cat_ready.run[super::entities::cycle(tick, 10, 2, 0)];
        let sx = behind - cat.w * cast_px * 0.5;
        cat.draw_screen(sx, ground - cat.h * cast_px, cast_px, WHITE);
    }
    draw_rectangle(
        start - line_from,
        ground,
        spacing * 3.0 + line_from + 90.0 * u,
        (4.0 * u).round(),
        to_color([26, 28, 44, 160]),
    );

    centred(
        font,
        &pick_line(info.party),
        cx,
        ground + 14.0 * u,
        (2.0 * u).round().max(1.0),
        palette::TEXT_GOLD,
    );

    if blink(info.secs, 1.0) {
        centred(
            font,
            if info.under_way {
                "PRESS ENTER TO CONTINUE"
            } else {
                "PRESS ENTER TO START"
            },
            cx,
            ground + 44.0 * u,
            (4.0 * u).round(),
            palette::TEXT,
        );
    }

    let small = (2.0 * u).round().max(1.0);
    if info.unsaved {
        centred(font, UNSAVED, cx, 12.0 * u, small, palette::TEXT_WARN);
    }
    if let Some(archive) = &info.archive {
        centred(
            font,
            &run_line(archive),
            cx,
            ground + 84.0 * u,
            small,
            palette::TEXT,
        );
    }
    draw_rectangle(
        0.0,
        h - 84.0 * u,
        w,
        84.0 * u,
        faded([12, 14, 34, 255], 0.55),
    );
    let lines = key_lines(info.party);
    let mut y = h - 70.0 * u;
    for line in lines {
        centred(font, &line, cx, y, small, palette::TEXT_DIM);
        y += 22.0 * u;
    }
    if info.high_score > 0 {
        let best = format!("BEST {}", padded(info.high_score, 6));
        let bx = w - 20.0 * u - PixelFont::width(&best, tag_px);
        // Under the warning, if there is one.
        let y = if info.unsaved { 40.0 } else { 20.0 } * u;
        font.draw_shadowed(&best, bx, y, tag_px, palette::TEXT_GOLD, 1.0);
    }
}

/// The keys, at the bottom.
fn key_lines(party: Party) -> [String; 2] {
    if !party.two_players {
        return [
            "ARROWS OR A D: MOVE    SPACE Z W UP: JUMP    SHIFT OR X: RUN".into(),
            "ESC OR P: PAUSE    M: MUTE    - =: VOLUME    ESC: QUIT".into(),
        ];
    }
    let line = |hero: Character, moves: &str, run: &str, slam: &str, dash: &str, cat: &str| {
        let own = match hero {
            Character::Nico => format!("{slam}: SLAM IN A JUMP"),
            Character::Lola => format!("{dash}: DASH    {cat}: CAT"),
        };
        let name = hero.name().to_uppercase();
        format!("{name}    {moves}: MOVE, JUMP    {run}: RUN    {own}")
    };
    [
        line(party.lead, "A D W", "LEFT SHIFT", "S", "C", "V"),
        line(
            party.lead.other(),
            "ARROWS",
            "RIGHT SHIFT",
            "DOWN",
            "RIGHT CTRL",
            "/",
        ),
    ]
}

/// How to start a fate run, and how the last ones went.
fn run_line(archive: &Archive) -> String {
    let keys = "R: FATE RUN    T: RUN OF THE DAY";
    match archive.played {
        0 => keys.to_owned(),
        played => format!("{keys}    {} WON OF {played}", archive.won),
    }
}

/// Who was picked, how to change it, and the keys that come with it.
fn pick_line(party: Party) -> String {
    let lead = party.lead.name().to_uppercase();
    let other = party.lead.other().name().to_uppercase();
    if party.two_players {
        format!("< {lead}: LETTERS + {other}: ARROWS >    DOWN: {lead} ALONE")
    } else if party.both {
        format!("< {lead} + {other} >  DOWN: 2 PLAYERS    Q: SWITCH    E: WAIT THERE")
    } else {
        let keys = match party.lead {
            Character::Nico => "DOWN IN A JUMP: SLAM",
            Character::Lola => "C: DASH    V: CAT",
        };
        format!("< {lead} >  LEFT RIGHT: CHOOSE    DOWN: + {other}    {keys}")
    }
}

/// Seconds the level's name stays up when it starts.
pub const BANNER_SECS: f32 = 2.4;

/// The level's number and name, sliding in and out as it starts.
pub fn draw_banner(font: &PixelFont, number: &str, name: &str, since: f32, w: f32, h: f32) {
    if since >= BANNER_SECS {
        return;
    }
    let u = ui_scale(h);
    let shown = (since / 0.25)
        .min((BANNER_SECS - since) / 0.35)
        .clamp(0.0, 1.0);
    let bar = 92.0 * u * shown;
    let cy = h * 0.3;
    draw_rectangle(0.0, cy - bar * 0.5, w, bar, faded([12, 14, 34, 255], 0.7));
    if shown < 1.0 {
        return;
    }
    let px = (4.0 * u).round();
    centred(font, number, w * 0.5, cy - 36.0 * u, px, palette::TEXT_GOLD);
    centred(font, name, w * 0.5, cy + 4.0 * u, px, palette::TEXT);
}

/// The pause overlay. `leave`: where Backspace goes, if the level can be left.
pub fn draw_pause(font: &PixelFont, leave: Option<&str>, w: f32, h: f32) {
    let u = ui_scale(h);
    dim(w, h, 0.45);
    let (cx, cy) = (w * 0.5, h * 0.5);
    let wide = 800.0 * u;
    panel(cx, cy, wide, 200.0 * u, u);
    centred(
        font,
        "PAUSED",
        cx,
        cy - 70.0 * u,
        (7.0 * u).round(),
        palette::TEXT,
    );
    let small = (3.0 * u).round();
    let keys = match leave {
        Some(to) => format!("ENTER: RESUME   BACKSPACE: {to}"),
        None => "ENTER OR ESC: RESUME".to_owned(),
    };
    centred(
        font,
        &keys,
        cx,
        cy + 10.0 * u,
        fitting(&keys, small, wide - 2.0 * MARGIN * u),
        palette::TEXT_GOLD,
    );
    centred(
        font,
        "M: MUTE   - =: VOLUME   F: EFFECTS",
        cx,
        cy + 48.0 * u,
        small,
        palette::TEXT_DIM,
    );
}

/// The victory screen: the score with the time bonus counting in, and what
/// the level brought.
pub fn draw_victory(
    font: &PixelFont,
    world: &World,
    outcome: Option<Outcome>,
    high_score: u32,
    since: f32,
    w: f32,
    h: f32,
) {
    let u = ui_scale(h);
    dim(w, h, (since / 0.4).clamp(0.0, 1.0) * 0.4);
    let (cx, cy) = (w * 0.5, h * 0.5);
    let wide = 600.0 * u;
    panel(cx, cy, wide, 330.0 * u, u);
    centred(
        font,
        match world.exit() {
            Some(Exit::Secret) => "SECRET EXIT!",
            _ => "LEVEL CLEAR!",
        },
        cx,
        cy - 135.0 * u,
        (7.0 * u).round(),
        palette::TEXT_GOLD,
    );
    if let Some(news) = outcome.and_then(news) {
        centred(
            font,
            news,
            cx,
            cy + 94.0 * u,
            fitting(news, (2.0 * u).round(), wide - 2.0 * MARGIN * u),
            [96, 232, 210, 255],
        );
    }

    let px = (3.0 * u).round();
    let bonus = world.time_bonus();
    let counted = tally(bonus, since - 0.6, 1.2);
    let score = world.score().saturating_sub(bonus) + counted;
    let rows = [
        ("COINS", padded(world.coin_count(), 2), palette::TEXT),
        ("TIME BONUS", format!("+{counted}"), palette::TEXT),
        ("SCORE", padded(score, 6), palette::TEXT_GOLD),
        ("BEST", padded(high_score.max(score), 6), palette::TEXT_DIM),
    ];
    let left = cx - 210.0 * u;
    let right = cx + 210.0 * u;
    let mut y = cy - 50.0 * u;
    for (label, value, colour) in rows {
        font.draw_shadowed(label, left, y, px, palette::TEXT_DIM, 1.0);
        font.draw_shadowed(
            &value,
            right - PixelFont::width(&value, px),
            y,
            px,
            colour,
            1.0,
        );
        y += 38.0 * u;
    }
    if since > 2.0 && blink(since, 1.0) {
        centred(
            font,
            "PRESS ENTER",
            cx,
            cy + 124.0 * u,
            (3.0 * u).round(),
            palette::TEXT,
        );
    }
}

/// What to tell about a finished level, if anything.
fn news(outcome: Outcome) -> Option<&'static str> {
    if outcome.finale {
        Some("PEACE IN ALL THE WORLDS. THANK YOU FOR PLAYING!")
    } else if outcome.exit == Exit::Secret {
        Some("A HIDDEN PATH OPENS ON THE MAP")
    } else if outcome.lives > 0 {
        Some("A STAR! ONE MORE LIFE")
    } else {
        None
    }
}

/// Whom a seed is for.
fn who(party: Party) -> &'static str {
    match (party.both, party.lead) {
        (true, _) => "NICO AND LOLA",
        (false, Character::Nico) => "NICO ALONE",
        (false, Character::Lola) => "LOLA ALONE",
    }
}

/// The end of a fate run, won or lost: how far, how well, and the seed to share.
pub fn draw_run_over(font: &PixelFont, run: &Run, world: &World, since: f32, w: f32, h: f32) {
    let u = ui_scale(h);
    dim(w, h, (since / 0.6).clamp(0.0, 1.0) * 0.6);
    let (cx, cy) = (w * 0.5, h * 0.5);
    panel(cx, cy, 700.0 * u, 400.0 * u, u);
    let (title, colour) = if run.won() {
        ("FATE WAS KIND", palette::TEXT_GOLD)
    } else {
        ("FATE HAD OTHER PLANS", palette::TEXT_WARN)
    };
    let big = (5.0 * u).round();
    centred(font, title, cx, cy - 160.0 * u, big, colour);
    let px = (3.0 * u).round();
    let secs = (run.ticks() as f32 * TICK) as u32;
    let rows = [
        (
            "ROOMS",
            format!("{} OF {}", run.crossed(), run.plan().stages()),
        ),
        ("TIME", format!("{}:{:02}", secs / 60, secs % 60)),
        ("COINS", world.coin_count().to_string()),
        ("SCORE", padded(world.score(), 6)),
        ("SEED", run.plan().seed.to_string()),
        // The same seed is another run for another party.
        ("WITH", who(run.plan().party).to_owned()),
    ];
    let (left, right) = (cx - 290.0 * u, cx + 290.0 * u);
    let mut y = cy - 100.0 * u;
    for (label, value) in rows {
        font.draw_shadowed(label, left, y, px, palette::TEXT_DIM, 1.0);
        let x = right - PixelFont::width(&value, px);
        font.draw_shadowed(&value, x, y, px, palette::TEXT, 1.0);
        y += 38.0 * u;
    }
    if since > 1.0 {
        let keys = if run.won() {
            "ENTER: TITLE"
        } else {
            "ENTER: THE SAME RUN AGAIN    ESC: LEAVE"
        };
        centred(
            font,
            keys,
            cx,
            cy + 140.0 * u,
            (2.0 * u).round(),
            palette::TEXT_GOLD,
        );
    }
}

/// The game-over screen.
pub fn draw_game_over(
    font: &PixelFont,
    world: &World,
    high_score: u32,
    since: f32,
    w: f32,
    h: f32,
) {
    let u = ui_scale(h);
    dim(w, h, (since / 0.6).clamp(0.0, 1.0) * 0.6);
    let (cx, cy) = (w * 0.5, h * 0.5);
    panel(cx, cy, 660.0 * u, 260.0 * u, u);
    centred(
        font,
        "GAME OVER",
        cx,
        cy - 100.0 * u,
        (8.0 * u).round(),
        palette::TEXT_WARN,
    );
    let px = (3.0 * u).round();
    let left = cx - 210.0 * u;
    let right = cx + 210.0 * u;
    let rows = [
        ("SCORE", padded(world.score(), 6), palette::TEXT),
        ("BEST", padded(high_score, 6), palette::TEXT_DIM),
    ];
    let mut y = cy - 20.0 * u;
    for (label, value, colour) in rows {
        font.draw_shadowed(label, left, y, px, palette::TEXT_DIM, 1.0);
        font.draw_shadowed(
            &value,
            right - PixelFont::width(&value, px),
            y,
            px,
            colour,
            1.0,
        );
        y += 38.0 * u;
    }
    if since > 1.0 {
        centred(
            font,
            "ENTER: TRY AGAIN    ESC: LEAVE",
            cx,
            cy + 80.0 * u,
            px,
            palette::TEXT_GOLD,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tally_counts_up_and_stops_at_the_total() {
        assert_eq!(tally(1000, -1.0, 1.0), 0);
        assert_eq!(tally(1000, 0.0, 1.0), 0);
        assert_eq!(tally(1000, 0.5, 1.0), 500);
        assert_eq!(tally(1000, 9.0, 1.0), 1000);
        assert_eq!(tally(1000, f32::NAN, 1.0), 1000);
        assert_eq!(tally(1000, 0.3, 0.0), 1000);
    }

    #[test]
    fn the_title_fits_the_window() {
        let mut lines = vec![UNSAVED.to_owned()];
        for lead in [Character::Nico, Character::Lola] {
            let parties = [
                Party::alone(lead),
                Party::both(lead),
                Party::two_players(lead),
            ];
            for party in parties {
                lines.push(pick_line(party));
                lines.extend(key_lines(party));
            }
        }
        let played = Archive {
            played: 999,
            won: 999,
            ..Archive::default()
        };
        lines.push(run_line(&played));
        for (w, h) in [
            (640.0, 480.0),
            (800.0, 600.0),
            (1024.0, 768.0),
            (1200.0, 900.0),
            (1280.0, 720.0),
            (1440.0, 900.0),
        ] {
            for line in &lines {
                let px = fitting(line, (2.0 * ui_scale(h)).round(), w);
                assert!(PixelFont::width(line, px) <= w + 0.01, "{w}x{h}: {line}");
                // Letters 7 px tall are the least that can be read.
                assert!(px >= 1.0, "{w}x{h}: {line}");
            }
        }
        // Smaller only where it has to be.
        assert_eq!(fitting(&lines[0], 2.0, 1280.0), 2.0);
        assert_eq!(fitting("PAUSED", 7.0, 250.0), 7.0);
        assert_eq!(fitting("PAUSED", 7.0, 210.0), 6.0);
    }

    #[test]
    fn blink_is_on_half_the_time() {
        let on = (0..100).filter(|i| blink(*i as f32 * 0.01, 1.0)).count();
        assert_eq!(on, 50);
        assert!(!blink(0.2, 0.0));
    }
}
