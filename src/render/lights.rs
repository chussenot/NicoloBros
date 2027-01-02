//! What shines in a level, and how dark it is without it. Pure: reads the
//! world, returns lights in screen pixels for [`super::stage`].

use nicolo_bros::game::world::GOAL_H;
use nicolo_bros::game::{Theme, World};
use nicolo_bros::mood::Mood;

use super::atmosphere::Atmosphere;
use super::camera::View;

/// The most lights the shader takes.
pub const MAX_LIGHTS: usize = 24;

/// A round light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// Its middle and its reach, in screen pixels.
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    /// What it adds to each channel at its middle.
    pub tint: [f32; 3],
}

/// The light everywhere in a level of `theme`.
pub fn ambient(theme: Theme, mood: &Mood) -> [f32; 3] {
    let [r, g, b] = match theme {
        Theme::Meadow => [1.0, 1.0, 1.0],
        Theme::Cave => [0.52, 0.5, 0.72],
        Theme::Glacier => [0.93, 0.96, 1.0],
    };
    // Trouble dims the day, blue first.
    let d = mood.danger * 0.16;
    [r * (1.0 - d * 0.5), g * (1.0 - d), b * (1.0 - d)]
}

/// Every light in view, the nearest to a hero first if there are too many.
/// `pulse` is 1 on the beat and falls to 0 before the next.
pub fn gather(world: &World, view: &View, air: &Atmosphere, mood: &Mood, pulse: f32) -> Vec<Light> {
    // By day a light only tints what is near it.
    let power = match world.level().rules().theme {
        Theme::Meadow => 0.22,
        Theme::Cave => 1.0,
        Theme::Glacier => 0.35,
    };
    let heroes: Vec<_> = world.played().map(|hero| hero.center()).collect();
    let (w, h) = view.world_size();
    let mut lights: Vec<(f32, Light)> = Vec::new();
    let mut add = |x: f32, y: f32, radius: f32, tint: [f32; 3], strength: f32| {
        let seen = x > view.left - radius
            && x < view.left + w + radius
            && y > view.top - radius
            && y < view.top + h + radius;
        if !seen {
            return;
        }
        let (sx, sy) = view.to_screen(x, y);
        lights.push((
            heroes
                .iter()
                .map(|hero| (x - hero.x).hypot(y - hero.y))
                .fold(f32::MAX, f32::min),
            Light {
                x: sx,
                y: sy,
                radius: view.scale(radius),
                tint: tint.map(|c| c * strength * power),
            },
        ));
    };

    // Each hero's own light, wider and warmer on a streak. By day it would
    // only draw a disc on the sky.
    let lamp = if power < 1.0 { 0.35 } else { 0.85 };
    for hero in world.played() {
        let c = hero.center();
        add(
            c.x,
            c.y,
            200.0 + 70.0 * mood.flow + 12.0 * pulse,
            [0.62, 0.55 - 0.05 * mood.flow, 0.4 - 0.15 * mood.flow],
            lamp + 0.35 * mood.flow,
        );
    }
    if let Some(cat) = world.familiar().filter(|cat| !cat.is_gone()) {
        let c = cat.center();
        add(c.x, c.y, 80.0, [0.35, 0.25, 0.6], 0.8);
    }
    for coin in world.coins().iter().filter(|c| !c.collected()) {
        let c = coin.center();
        add(c.x, c.y, 52.0 + 10.0 * pulse, [0.7, 0.55, 0.15], 0.8);
    }
    for checkpoint in world.checkpoints().iter().filter(|c| c.activated()) {
        let b = checkpoint.base();
        add(b.x, b.y - 48.0, 120.0, [0.7, 0.5, 0.25], 0.8);
    }
    for goal in world.goal().into_iter().chain(world.secret_exit()) {
        let b = goal.base();
        let on = if world.goal_is_open() { 1.0 } else { 0.35 };
        add(
            b.x,
            b.y - GOAL_H,
            130.0 + 20.0 * pulse,
            [0.5, 0.7, 0.75],
            on,
        );
    }
    // Nothing that bites is ever lost in the dark.
    for enemy in world.enemies().iter().filter(|e| e.is_harmful()) {
        let f = enemy.feet();
        add(f.x, f.y - 12.0, 64.0, [0.6, 0.32, 0.38], 0.8);
    }
    if let Some(boss) = world.boss().filter(|b| !b.is_defeated()) {
        let f = boss.feet();
        add(f.x, f.y - 30.0, 170.0, [0.75, 0.35, 0.4], 0.9);
    }
    for (x, y, glow) in air.glowing() {
        add(x, y, 38.0, [0.35, 0.75, 0.1], glow);
    }

    lights.sort_by(|a, b| a.0.total_cmp(&b.0));
    lights.truncate(MAX_LIGHTS);
    lights.into_iter().map(|(_, light)| light).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nicolo_bros::game::Level;

    fn world(rows: &[&str]) -> World {
        World::new(Level::parse(&rows.join("\n")).expect("test level parses"))
    }

    const VIEW: View = View {
        left: 0.0,
        top: 0.0,
        zoom: 1.0,
        screen_w: 800.0,
        screen_h: 480.0,
    };

    #[test]
    fn the_hero_and_what_matters_shine() {
        let world = world(
            &[
                "................................................................",
                "...P..oo..w..C...............................................G...",
                "################################################################",
            ]
            .map(|r| &r[..64]),
        );
        let lights = gather(&world, &VIEW, &Atmosphere::new(), &Mood::default(), 0.0);
        // The hero, two coins and the walker; not the far goal, nor the
        // checkpoint still to reach.
        assert_eq!(lights.len(), 4);
        let hero = world.player().center();
        assert_eq!((lights[0].x, lights[0].y), (hero.x.round(), hero.y.round()));
    }

    #[test]
    fn too_many_lights_keep_the_nearest() {
        let world = world(&[
            "...oooooooooooooooooooo.........",
            "...oooooooooooooooooooo.........",
            "...P........C..........G........",
            "################################",
        ]);
        let lights = gather(&world, &VIEW, &Atmosphere::new(), &Mood::default(), 1.0);
        assert_eq!(lights.len(), MAX_LIGHTS);
        let far = |l: &Light| (l.x - lights[0].x).hypot(l.y - lights[0].y);
        assert!(lights.windows(2).all(|w| far(&w[0]) <= far(&w[1]) + 1.5));
    }

    #[test]
    fn only_the_caves_are_dark() {
        let calm = Mood::default();
        assert_eq!(ambient(Theme::Meadow, &calm), [1.0; 3]);
        assert!(ambient(Theme::Cave, &calm)[0] < 0.6);
        let danger = Mood {
            danger: 1.0,
            ..calm
        };
        assert!(ambient(Theme::Meadow, &danger)[2] < 1.0);
    }

    #[test]
    fn each_player_has_a_light() {
        use nicolo_bros::game::{Carry, Character, Party};
        let map = "P......\n#######";
        let lights = |party: Party| {
            let level = std::sync::Arc::new(Level::parse(map).unwrap());
            let world = World::enter(level, party, Carry::default());
            gather(&world, &VIEW, &Atmosphere::new(), &Mood::default(), 0.0).len()
        };
        let lola = Character::Lola;
        assert_eq!(
            lights(Party::two_players(lola)),
            lights(Party::both(lola)) + 1
        );
    }
}
