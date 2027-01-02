//! How the game feels right now, as a few numbers between 0 and 1.
//!
//! [`MoodTracker`] reads the world and its events; the music
//! ([`crate::audio`]) and the picture (the frontend) both follow the one
//! [`Mood`] it keeps, so what is heard and what is seen swell together. It
//! only reads: nothing here reaches the simulation.

use crate::events::GameEvent;
use crate::game::boss::BOSS_HP;
use crate::game::fate::{sight, ZoneState};
use crate::game::player::RUN_SPEED;
use crate::game::{Character, World, TILE};

/// The state of the moment. Everything runs from 0 to 1 except `rest`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mood {
    /// How fast the hero is going: 0 still, 1 at a run.
    pub pace: f32,
    /// The streak: deeds in a row fill it, standing around drains it, a hit
    /// empties it.
    pub flow: f32,
    /// How long the hero has been in the air; 1 after a long jump.
    pub air: f32,
    /// How near trouble is: an enemy, a boss, the end of the time.
    pub danger: f32,
    /// How near something undecided is: a zone of chance nobody has looked at.
    pub doubt: f32,
    /// One heart left.
    pub frail: f32,
    /// Ears ringing: 1 at a hit, then it passes.
    pub stun: f32,
    /// A life was just lost.
    pub dead: bool,
    /// Seconds since the last deed.
    pub rest: f32,
    /// Whose notes sound.
    pub character: Character,
}

impl Default for Mood {
    fn default() -> Self {
        Self {
            pace: 0.0,
            flow: 0.0,
            air: 0.0,
            danger: 0.0,
            doubt: 0.0,
            frail: 0.0,
            stun: 0.0,
            dead: false,
            rest: f32::MAX,
            character: Character::Nico,
        }
    }
}

/// Seconds of flight for [`Mood::air`] to be full.
const AIR_SECS: f32 = 0.5;
/// How far an enemy is felt, and from how near it cannot get worse, px.
const DANGER_FAR: f32 = 300.0;
const DANGER_NEAR: f32 = 70.0;
/// How far beyond their sight, which decides it, heroes feel something undecided, px.
const DOUBT_REACH: f32 = 10.0 * TILE;
/// Time left at which the clock is a danger, in seconds.
pub const HURRY_SECS: f32 = 30.0;
/// The time a hit rings for.
const STUN_SECS: f32 = 1.3;

/// Keeps the [`Mood`] from frame to frame.
#[derive(Clone, Debug, Default)]
pub struct MoodTracker {
    mood: Mood,
}

impl MoodTracker {
    pub fn mood(&self) -> &Mood {
        &self.mood
    }

    /// Nothing is going on: a menu, or a fresh run.
    pub fn reset(&mut self) {
        self.mood = Mood::default();
    }

    /// On the map: the hero strolls or stands.
    pub fn stroll(&mut self, walking: bool, character: Character, dt: f32) {
        let pace = self.mood.pace;
        self.reset();
        self.mood.character = character;
        self.mood.pace = ease(pace, if walking { 0.7 } else { 0.0 }, 0.3, 0.8, dt);
    }

    /// One frame of play: `events` are the frame's, `world` is the world
    /// after them, `dt` the time that passed in the game.
    pub fn play(&mut self, world: &World, events: &[GameEvent], dt: f32) {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        let mood = &mut self.mood;
        let player = world.player();
        mood.character = player.character();
        mood.dead = player.is_dead();

        let speed = if mood.dead {
            0.0
        } else {
            // Of two players, the one with more going on.
            let speeds = world.played().map(|hero| hero.velocity().x.abs());
            (speeds.fold(0.0, f32::max) / RUN_SPEED).min(1.0)
        };
        mood.pace = ease(mood.pace, speed, 0.2, 0.9, dt);

        mood.air = if mood.dead || world.played().all(|hero| hero.on_ground()) {
            ease(mood.air, 0.0, 0.05, 0.05, dt)
        } else {
            (mood.air + dt / AIR_SECS).min(1.0)
        };

        mood.rest += dt;
        // Standing about costs a streak more than running on does.
        let drain = if mood.pace < 0.2 { 0.16 } else { 0.05 };
        mood.flow = (mood.flow - drain * dt).max(0.0);
        mood.stun = (mood.stun - dt / STUN_SECS).max(0.0);
        for event in events {
            let gain = deed(event);
            if gain > 0.0 {
                mood.rest = 0.0;
                mood.flow = (mood.flow + gain).min(1.0);
            }
            if matches!(event, GameEvent::PlayerHurt | GameEvent::PlayerDied) {
                mood.flow = 0.0;
                mood.stun = 1.0;
            }
        }

        mood.danger = ease(mood.danger, threat(world), 0.25, 1.2, dt);
        mood.doubt = ease(mood.doubt, doubt(world), 0.3, 0.1, dt);
        let frail = !mood.dead && world.hearts() == 1 && world.max_hearts() > 1;
        mood.frail = ease(mood.frail, f32::from(u8::from(frail)), 0.3, 0.3, dt);
    }
}

/// What an event adds to the streak.
fn deed(event: &GameEvent) -> f32 {
    match event {
        GameEvent::CoinCollected { .. } => 0.07,
        GameEvent::DashStarted { .. }
        | GameEvent::Rebounded { .. }
        | GameEvent::Bounced { .. }
        | GameEvent::BlockBroken { .. }
        | GameEvent::Sprung { .. }
        | GameEvent::Launched { .. } => 0.06,
        GameEvent::EnemyStomped { .. } | GameEvent::CatStruck { .. } => 0.22,
        GameEvent::CheckpointReached { .. } => 0.3,
        GameEvent::BossHit { .. } => 0.35,
        GameEvent::BossDefeated { .. } | GameEvent::LevelComplete => 1.0,
        _ => 0.0,
    }
}

/// How much trouble the hero is in, 0 to 1.
fn threat(world: &World) -> f32 {
    let player = world.player();
    if player.is_dead() {
        return 0.0;
    }
    let nearest = world
        .enemies()
        .iter()
        .filter(|e| e.is_harmful())
        .flat_map(|e| world.played().map(move |hero| (e, hero.center())))
        .map(|(e, at)| (e.aabb().center_x() - at.x).hypot(e.feet().y - at.y))
        .fold(f32::MAX, f32::min);
    let mut threat = ((DANGER_FAR - nearest) / (DANGER_FAR - DANGER_NEAR)).clamp(0.0, 1.0);
    if let Some(boss) = world.boss().filter(|b| b.is_fighting()) {
        // It gets worse as the boss does.
        let lost = BOSS_HP.saturating_sub(boss.hp()) as f32 / BOSS_HP as f32;
        threat = threat.max(0.5 + 0.5 * lost);
    }
    if world.time_left() < HURRY_SECS {
        threat = threat.max(0.7);
    }
    threat
}

/// How near a zone is that could still be several things, 0 to 1.
fn doubt(world: &World) -> f32 {
    if world.player().is_dead() {
        return 0.0;
    }
    let zones = world.level().zones().iter().zip(world.fate().zones());
    let nearest = zones
        .filter(|(_, state)| **state == ZoneState::Unobserved)
        .flat_map(|(zone, _)| zone.cells())
        .flat_map(|cell| world.played().map(move |hero| (cell.center(), hero)))
        .map(|(cell, hero)| {
            let at = hero.center();
            (cell.x - at.x).hypot(cell.y - at.y) - sight(hero.character())
        })
        .fold(f32::MAX, f32::min);
    (1.0 - nearest / DOUBT_REACH).clamp(0.0, 1.0)
}

/// `from` on its way to `to`, in about `up` seconds if it rises and `down` if
/// it falls.
fn ease(from: f32, to: f32, up: f32, down: f32, dt: f32) -> f32 {
    let tau = if to > from { up } else { down };
    from + (to - from) * (1.0 - (-dt / tau).exp())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Game, Input, Level};

    const DT: f32 = 1.0 / 120.0;

    fn run(rows: &[&str], input: Input, steps: usize, tracker: &mut MoodTracker) -> Game {
        let level = Level::parse(&rows.join("\n")).expect("test level parses");
        let mut game = Game::with_level(level);
        game.step(&Input {
            start_pressed: true,
            ..Input::default()
        });
        for _ in 0..steps {
            game.step(&input);
            let events = game.drain_events();
            tracker.play(game.world().expect("playing"), &events, DT);
        }
        game
    }

    const FLAT: [&str; 3] = [
        "......................................................",
        "...P....................C.....................G.......",
        "######################################################",
    ];

    #[test]
    fn standing_still_is_quiet_and_running_is_not() {
        let mut still = MoodTracker::default();
        run(&FLAT, Input::default(), 240, &mut still);
        assert!(still.mood().pace < 0.01 && still.mood().danger < 0.01);
        assert!(still.mood().frail < 0.01 && !still.mood().dead);

        let mut running = MoodTracker::default();
        let input = Input {
            right: true,
            run: true,
            ..Input::default()
        };
        run(&FLAT, input, 180, &mut running);
        assert!(running.mood().pace > 0.9, "{:?}", running.mood());
    }

    #[test]
    fn coins_build_a_streak_that_drains_at_rest() {
        let rows = [
            "......................................................",
            "...P.ooooo..............C.....................G.......",
            "######################################################",
        ];
        let mut tracker = MoodTracker::default();
        let right = Input {
            right: true,
            ..Input::default()
        };
        let game = run(&rows, right, 200, &mut tracker);
        let built = tracker.mood().flow;
        assert!(built > 0.2, "five coins: {built}");
        for _ in 0..360 {
            tracker.play(game.world().expect("playing"), &[], DT);
        }
        assert!(tracker.mood().flow < built);
        assert!(tracker.mood().rest > 2.9);
    }

    #[test]
    fn a_hit_breaks_the_streak_and_rings() {
        let mut tracker = MoodTracker::default();
        let game = run(&FLAT, Input::default(), 10, &mut tracker);
        let world = game.world().expect("playing");
        let stomp = GameEvent::EnemyStomped { x: 0.0, y: 0.0 };
        tracker.play(world, &[stomp, stomp], DT);
        assert!(tracker.mood().flow > 0.4);
        tracker.play(world, &[GameEvent::PlayerHurt], DT);
        assert_eq!((tracker.mood().flow, tracker.mood().stun), (0.0, 1.0));
        for _ in 0..240 {
            tracker.play(world, &[], DT);
        }
        assert_eq!(tracker.mood().stun, 0.0, "it passes");
    }

    #[test]
    fn an_enemy_nearby_is_felt() {
        let rows = [
            "......................................................",
            "...P...w................C.....................G.......",
            "######################################################",
        ];
        let mut tracker = MoodTracker::default();
        run(&rows, Input::default(), 60, &mut tracker);
        assert!(tracker.mood().danger > 0.3, "{:?}", tracker.mood());
    }

    #[test]
    fn something_undecided_is_felt_until_it_is_decided() {
        for hero in Character::ALL {
            let level = crate::game::lab::find("fate").unwrap();
            let carry = crate::game::Carry::default();
            let mut world = World::enter(std::sync::Arc::new(level), hero, carry);
            let mut tracker = MoodTracker::default();
            let mut bot = crate::game::autopilot::Autopilot::default();
            let undecided = |world: &World| {
                let zones = world.fate().zones().iter();
                zones.filter(|z| **z == ZoneState::Unobserved).count()
            };
            // Lola starts in sight of the first, which leaves it no time to be felt.
            let mut most = 0.0f32;
            while undecided(&world) > 0 {
                world.step(&bot.input(&world), &mut Vec::new());
                tracker.play(&world, &[], DT);
                most = most.max(tracker.mood().doubt);
            }
            assert!(most > 0.55, "{hero:?} {most}");
            for _ in 0..60 {
                tracker.play(&world, &[], DT);
            }
            let left = tracker.mood().doubt;
            assert!(left < 0.05, "{hero:?} {left} half a second later");
        }
    }

    #[test]
    fn a_bad_time_step_changes_nothing_much() {
        let mut tracker = MoodTracker::default();
        let game = run(&FLAT, Input::default(), 10, &mut tracker);
        let before = *tracker.mood();
        tracker.play(game.world().expect("playing"), &[], f32::NAN);
        assert_eq!(*tracker.mood(), before);
    }

    #[test]
    fn the_second_players_run_counts_too() {
        let mut game = Game::with_level(Level::parse(&FLAT.join("\n")).unwrap());
        game.set_party(crate::game::Party::two_players(Character::Nico));
        game.step(&Input {
            start_pressed: true,
            ..Input::default()
        });
        let mut tracker = MoodTracker::default();
        for _ in 0..120 {
            game.step(&Input {
                second: crate::game::Pad {
                    right: true,
                    run: true,
                    ..crate::game::Pad::NONE
                },
                ..Input::default()
            });
            tracker.play(game.world().unwrap(), &[], DT);
        }
        assert!(tracker.mood().pace > 0.5, "{:?}", tracker.mood());
        for t in 0..30 {
            game.step(&Input {
                second: crate::game::Pad {
                    jump: true,
                    jump_pressed: t == 0,
                    ..crate::game::Pad::NONE
                },
                ..Input::default()
            });
            tracker.play(game.world().unwrap(), &[], DT);
        }
        assert!(tracker.mood().air > 0.1, "{:?}", tracker.mood());
    }
}
