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

/// What a technique gives, in the order of `MEASURES`.
type Measure = [f32; 7];

const MEASURES: [&str; 7] = [
    // From the technique's start until the hero stands for good, dash over, px.
    "covered",
    // The longest flight, px along the ground.
    "flight",
    // The highest the feet went above where they started, px.
    "rise",
    // The top speed, px/s.
    "top",
    // The speed 0.1 s after the last tick at the top one; for a technique that
    // adds none, 0.1 s after its start.
    "after 0.1 s",
    // The lowest speed from there on: a landing that cuts speed shows here.
    "slowest",
    // Ticks from the top speed until it is back to a run's.
    "back to a run",
];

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

/// Plays `script` for three seconds after a second's run-up and measures it. The
/// script's tick 0 is the end of the run-up and the start of the technique.
fn measure(script: impl Fn(usize) -> Input) -> Measure {
    let mut world = World::with_character(runway(), Character::Lola);
    let mut events = Vec::new();
    for _ in 0..120 {
        world.step(&RUN, &mut events);
    }
    let start = world.player().feet();
    let mut left_at = start.x;
    let (mut covered, mut flight, mut rise) = (None, 0.0_f32, 0.0_f32);
    let mut speeds = Vec::new();
    for t in 0..360 {
        world.step(&script(t), &mut events);
        let player = world.player();
        let feet = player.feet();
        if player.on_ground() {
            left_at = feet.x;
        }
        if player.on_ground() && !player.is_dashing() {
            covered.get_or_insert(feet.x - start.x);
        } else {
            covered = None;
        }
        flight = flight.max(feet.x - left_at);
        rise = rise.max(start.y - feet.y);
        speeds.push(player.velocity().x);
    }
    let top = speeds.iter().copied().fold(0.0, f32::max);
    let from = if top > RUN_SPEED {
        speeds.iter().rposition(|v| *v == top).unwrap()
    } else {
        0
    };
    let after = &speeds[from..];
    let back = after.iter().position(|v| *v <= RUN_SPEED).unwrap();
    [
        covered.unwrap(),
        flight,
        rise,
        top,
        after[12],
        after.iter().copied().fold(top, f32::min),
        back as f32,
    ]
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

fn check(name: &str, measured: Measure, expected: [RangeInclusive<f32>; 7]) {
    println!("{name}:");
    for (what, value) in MEASURES.iter().zip(measured) {
        println!("    {what}: {value:.0}");
    }
    for ((what, value), range) in MEASURES.iter().zip(measured).zip(expected) {
        assert!(range.contains(&value), "{name}, {what}: {value}, {range:?}");
    }
}

#[test]
fn techniques_measure_what_the_document_says() {
    check(
        "running jump",
        measure(|t| jump_at(0, t)),
        [
            215.0..=240.0,
            210.0..=235.0,
            135.0..=155.0,
            330.0..=330.0,
            330.0..=330.0,
            330.0..=330.0,
            0.0..=0.0,
        ],
    );
    check(
        "dash",
        measure(|t| Input {
            dash_pressed: t == 0,
            ..RUN
        }),
        [
            92.0..=100.0,
            0.0..=0.0,
            0.0..=0.0,
            480.0..=480.0,
            400.0..=420.0,
            330.0..=330.0,
            24.0..=28.0,
        ],
    );
    check(
        "jump out of a dash",
        measure(|t| Input {
            dash_pressed: t == 0,
            ..jump_at(DASH_TICKS as usize - 2, t)
        }),
        [
            350.0..=380.0,
            255.0..=285.0,
            135.0..=155.0,
            480.0..=480.0,
            445.0..=465.0,
            330.0..=330.0,
            60.0..=80.0,
        ],
    );
}
