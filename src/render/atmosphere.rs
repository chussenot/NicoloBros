//! What floats in the air of a level: pollen over the meadow, fireflies in
//! the caverns, glints of frost on the glacier. They drift on their own and
//! are swept along when the hero rushes by. Decoration only; [`Atmosphere`]
//! is pure and tested, [`draw`] paints it.

use std::f32::consts::TAU;

use macroquad::prelude::draw_rectangle;
use nicolo_bros::game::{Theme, World};

use super::camera::View;
use super::palette::{faded, Rgba};

/// How many motes fill a view.
pub const MOTES: usize = 44;
/// How near the hero must pass to sweep one along, px.
const WAKE: f32 = 64.0;
/// Motes live this far beyond the view before they come back in, px.
const MARGIN: f32 = 40.0;
const MAX_DT: f32 = 0.1;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Mote {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    /// Where it is in its sway and its blinking, in turns.
    phase: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Atmosphere {
    motes: Vec<Mote>,
    theme: Theme,
    secs: f32,
    /// 1 on the beat.
    pulse: f32,
}

impl Default for Atmosphere {
    fn default() -> Self {
        Self::new()
    }
}

impl Atmosphere {
    pub fn new() -> Self {
        Self {
            motes: Vec::new(),
            theme: Theme::Meadow,
            secs: 0.0,
            pulse: 0.0,
        }
    }

    /// Fills the view anew (another run, another place).
    pub fn reset(&mut self, world: &World, view: &View) {
        self.theme = world.level().rules().theme;
        let (w, h) = view.world_size();
        // Evenly strewn without looking it: two irrational steps.
        self.motes = (0..MOTES)
            .map(|i| {
                let i = i as f32;
                Mote {
                    x: view.left + (i * 0.618_034).fract() * w,
                    y: view.top + (i * 0.754_878).fract() * h,
                    vx: 0.0,
                    vy: 0.0,
                    phase: (i * 0.414_214).fract(),
                }
            })
            .collect();
    }

    /// Advances by `dt` seconds. `pulse` is 1 on the music's beat.
    pub fn update(&mut self, world: &World, view: &View, pulse: f32, dt: f32) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, MAX_DT)
        } else {
            0.0
        };
        self.secs += dt;
        self.pulse = pulse;
        let (drift_x, drift_y, sway) = match self.theme {
            Theme::Meadow => (14.0, 5.0, 12.0),
            Theme::Cave => (0.0, -4.0, 22.0),
            Theme::Glacier => (-10.0, 12.0, 8.0),
        };
        let (w, h) = view.world_size();
        for mote in &mut self.motes {
            for hero in world.played() {
                let (at, speed) = (hero.center(), hero.velocity());
                let near = (1.0 - (mote.x - at.x).hypot(mote.y - at.y) / WAKE).max(0.0);
                let pull = (near * 9.0 * dt).min(1.0);
                mote.vx += (speed.x * 0.6 - mote.vx) * pull;
                mote.vy += (speed.y * 0.4 - 30.0 - mote.vy) * pull;
            }
            let keep = (-1.6 * dt).exp();
            mote.vx *= keep;
            mote.vy *= keep;
            let turn = TAU * (self.secs * 0.17 + mote.phase);
            mote.x += (mote.vx + drift_x + turn.sin() * sway) * dt;
            mote.y += (mote.vy + drift_y + (turn * 1.7).cos() * sway * 0.6) * dt;
            // Out of one side, in by the other: the air is always full.
            let (left, top) = (view.left - MARGIN, view.top - MARGIN);
            mote.x = left + (mote.x - left).rem_euclid(w + 2.0 * MARGIN);
            mote.y = top + (mote.y - top).rem_euclid(h + 2.0 * MARGIN);
        }
    }

    /// The motes that give light, and how much (0 to 1).
    pub fn glowing(&self) -> impl Iterator<Item = (f32, f32, f32)> + '_ {
        let few = if self.theme == Theme::Cave { 3 } else { 0 };
        self.motes
            .iter()
            .step_by(few.max(1))
            .take(if few == 0 { 0 } else { MOTES })
            .map(|m| (m.x, m.y, self.shine(m)))
    }

    /// How bright `mote` is now: each blinks at its own time, a little more
    /// on the beat.
    fn shine(&self, mote: &Mote) -> f32 {
        let blink = (TAU * (self.secs * 0.23 + mote.phase * 3.0)).sin() * 0.5 + 0.5;
        (blink * 0.75 + self.pulse * 0.25).clamp(0.0, 1.0)
    }
}

/// Paints the motes.
pub fn draw(air: &Atmosphere, view: &View) {
    const POLLEN: [Rgba; 3] = [
        [255, 250, 200, 255],
        [255, 206, 226, 255],
        [255, 255, 255, 255],
    ];
    for (i, mote) in air.motes.iter().enumerate() {
        let (x, y) = view.to_screen(mote.x, mote.y);
        let shine = air.shine(mote);
        let (colour, size) = match air.theme {
            Theme::Meadow => (
                faded(POLLEN[i % 3], 0.35 + 0.45 * shine),
                if i % 4 == 0 { 4.0 } else { 2.0 },
            ),
            Theme::Cave => (faded([206, 255, 92, 255], shine), 3.0),
            Theme::Glacier => (faded([255, 255, 255, 255], shine * shine), 3.0),
        };
        let s = view.scale(size).max(1.0);
        draw_rectangle(x - s * 0.5, y - s * 0.5, s, s, colour);
        if air.theme == Theme::Glacier && shine > 0.8 {
            // A glint: four short rays.
            draw_rectangle(x - s * 1.5, y - s * 0.17, s * 3.0, s * 0.34, colour);
            draw_rectangle(x - s * 0.17, y - s * 1.5, s * 0.34, s * 3.0, colour);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nicolo_bros::game::{Game, Input, Level};

    const VIEW: View = View {
        left: 0.0,
        top: 0.0,
        zoom: 1.5,
        screen_w: 1280.0,
        screen_h: 720.0,
    };

    fn game() -> Game {
        let rows = [
            "................................................",
            "...P....................C...............G.......",
            "################################################",
        ];
        let mut game = Game::with_level(Level::parse(&rows.join("\n")).expect("parses"));
        game.step(&Input {
            start_pressed: true,
            ..Input::default()
        });
        game
    }

    #[test]
    fn the_air_stays_full_and_near_the_view_however_it_moves() {
        let game = game();
        let world = game.world().expect("playing");
        let mut air = Atmosphere::new();
        air.reset(world, &VIEW);
        for step in 0..600 {
            let view = View {
                left: step as f32 * 9.0,
                ..VIEW
            };
            air.update(world, &view, 0.0, 1.0 / 60.0);
            let (w, _) = view.world_size();
            assert!(air
                .motes
                .iter()
                .all(|m| m.x >= view.left - MARGIN - 0.1 && m.x <= view.left + w + MARGIN + 0.1));
        }
        assert_eq!(air.motes.len(), MOTES);
        let before = air.clone();
        air.update(world, &VIEW, 0.0, f32::NAN);
        assert!(air.motes.iter().all(|m| m.x.is_finite()));
        assert_eq!(air.secs, before.secs);
    }

    #[test]
    fn a_running_hero_sweeps_it_along() {
        let mut game = game();
        let run = Input {
            right: true,
            run: true,
            ..Input::default()
        };
        for _ in 0..60 {
            game.step(&run);
        }
        let world = game.world().expect("playing");
        let c = world.player().center();
        let mut air = Atmosphere::new();
        air.reset(world, &VIEW);
        (air.motes[0].x, air.motes[0].y) = (c.x + 8.0, c.y);
        air.update(world, &VIEW, 0.0, 1.0 / 60.0);
        assert!(air.motes[0].vx > 10.0, "{:?}", air.motes[0]);
    }
}
