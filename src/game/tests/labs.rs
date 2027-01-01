//! The labs can be finished, and each technique measures what
//! `docs/research/movement-lab.md` says it does (`openspec`: movement-lab).

use std::ops::RangeInclusive;

use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::character::DASH_TICKS;
use crate::game::player::RUN_SPEED;

#[test]
fn every_lab_is_a_valid_level() {
    for name in lab::names() {
        let level = lab::find(name).expect("its own name");
        level
            .validate()
            .unwrap_or_else(|err| panic!("labs/{name}.txt: {err}"));
    }
    assert!(lab::find("nowhere").is_none());
}

#[test]
fn the_bot_finishes_the_momentum_room_as_each_hero() {
    let level = Arc::new(lab::find("momentum").unwrap());
    for character in Character::ALL {
        let mut world = World::enter(Arc::clone(&level), character, Carry::default());
        let mut bot = Autopilot::default();
        while world.status() == WorldStatus::Playing && world.time_left_secs() > 150 {
            world.step(&bot.input(&world), &mut Vec::new());
        }
        let x = world.player().center().x / TILE;
        assert_eq!(
            world.exit(),
            Some(Exit::Goal),
            "{character:?} at column {x}"
        );
        assert_eq!(world.lives(), world::START_LIVES, "{character:?}");
    }
}

/// What a technique gives.
#[derive(Debug)]
struct Measure {
    /// The longest flight, px along the ground.
    distance: f32,
    /// The highest the feet went above where they started, px.
    rise: f32,
    /// The top speed, px/s.
    top: f32,
    /// The speed 0.1 s after the last tick at the top one.
    kept: f32,
    /// Ticks from then until the speed is back to a run's.
    back: usize,
}

/// A long floor to run on.
fn runway() -> Level {
    let sky = ".".repeat(120);
    let map = format!(
        "{}{}P{}\n{}",
        format!("{sky}\n").repeat(12),
        ".".repeat(2),
        ".".repeat(117),
        "#".repeat(120)
    );
    Level::parse(&map).unwrap()
}

/// Plays `script` for three seconds after a second's run-up and measures the
/// flight and the speed. The script's tick 0 is the end of the run-up.
fn measure(who: Character, level: Level, script: impl Fn(usize, &World) -> Input) -> Measure {
    let mut world = World::with_character(level, who);
    let mut events = Vec::new();
    for _ in 0..120 {
        world.step(&RUN, &mut events);
    }
    let floor = world.player().feet().y;
    let (mut speeds, mut distance, mut rise) = (Vec::new(), 0.0_f32, 0.0_f32);
    let mut left_at = world.player().feet().x;
    for t in 0..360 {
        let input = script(t, &world);
        world.step(&input, &mut events);
        let feet = world.player().feet();
        if world.player().on_ground() {
            left_at = feet.x;
        }
        distance = distance.max((feet.x - left_at).abs());
        rise = rise.max(floor - feet.y);
        speeds.push(world.player().velocity().x.abs());
    }
    let top = speeds.iter().copied().fold(0.0, f32::max);
    let last = speeds.iter().rposition(|v| *v == top).unwrap_or(0);
    let back = speeds[last..].iter().position(|v| *v <= RUN_SPEED);
    Measure {
        distance,
        rise,
        top,
        kept: speeds[(last + 12).min(speeds.len() - 1)],
        back: back.unwrap_or(speeds.len() - last),
    }
}

const RUN: Input = Input { run: true, ..RIGHT };

/// Running, with jump pressed at tick `at` and held.
fn jump_at(at: usize, t: usize) -> Input {
    Input {
        jump: t >= at,
        jump_pressed: t == at,
        ..RUN
    }
}

fn check(
    name: &str,
    m: Measure,
    distance: RangeInclusive<f32>,
    rise: RangeInclusive<f32>,
    kept: RangeInclusive<f32>,
    back: RangeInclusive<usize>,
) {
    println!(
        "{name}: flight {:.0} px, rise {:.0} px, top {:.0} px/s, {:.0} px/s after 0.1 s, \
         back to a run in {} ticks",
        m.distance, m.rise, m.top, m.kept, m.back
    );
    assert!(distance.contains(&m.distance), "{name} distance: {m:?}");
    assert!(rise.contains(&m.rise), "{name} rise: {m:?}");
    assert!(kept.contains(&m.kept), "{name} kept: {m:?}");
    assert!(back.contains(&m.back), "{name} back: {m:?}");
}

#[test]
fn techniques_measure_what_the_document_says() {
    let lola = |script: fn(usize, &World) -> Input| measure(Character::Lola, runway(), script);
    check(
        "running jump",
        lola(|t, _| jump_at(0, t)),
        210.0..=235.0,
        135.0..=155.0,
        330.0..=330.0,
        0..=0,
    );
    check(
        "dash",
        lola(|t, _| Input {
            dash_pressed: t == 0,
            ..RUN
        }),
        0.0..=0.0,
        0.0..=0.0,
        330.0..=330.0,
        0..=1,
    );
    check(
        "jump out of a dash",
        lola(|t, _| Input {
            dash_pressed: t == 0,
            ..jump_at(DASH_TICKS as usize - 2, t)
        }),
        210.0..=235.0,
        135.0..=155.0,
        330.0..=330.0,
        0..=1,
    );
}
