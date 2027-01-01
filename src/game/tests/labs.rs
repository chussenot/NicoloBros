//! The labs can be finished, and each technique measures what
//! `docs/research/movement-lab.md` says it does (`openspec`: movement-lab).

use std::ops::RangeInclusive;

use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::character::DASH_TICKS;
use crate::game::physics::Facing;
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
fn the_momentum_room_has_every_part() {
    let level = lab::find("momentum").unwrap();
    let count = |want: fn(Tile) -> bool| {
        (0..level.height())
            .flat_map(|y| (0..level.width()).map(move |x| (x, y)))
            .filter(|(x, y)| want(level.tile(*x, *y)))
            .count()
    };
    assert!(count(|t| t == Tile::Spring) > 0);
    assert_eq!(level.platforms().len(), 2);
    assert!(level.enemy_spawns().len() >= 4, "a chain to bounce on");
    // Trenches in the floor, whose top row is 13: wider than a running jump, 7.
    let floor: String = (0..level.width())
        .map(|x| if level.is_solid(x, 13) { '#' } else { '.' })
        .collect();
    let gaps = floor.split('#').map(str::len);
    assert!(gaps.filter(|w| *w > 8).count() >= 3, "{floor}");
    // Two walls facing each other, four tiles apart, four rows high.
    assert!((7..=10).all(|y| level.is_solid(40, y)
        && level.is_solid(45, y)
        && (41..45).all(|x| !level.is_solid(x, y))));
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

/// Where the hero starts: room on both sides to run for three seconds.
const START_COL: usize = 40;
/// The row of the runway's floor.
const START_ROW: usize = 13;
/// The tick of the script when a dash meets the wall just in time.
const DASH_AT: usize = 28;
/// A running jump is down by then.
const FIRST_LANDING: usize = 90;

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

/// A long floor to run on, `part` in its place in the floor or on it.
fn runway(part: Part) -> Level {
    const WIDTH: usize = 160;
    let mut air = ".".repeat(WIDTH);
    let mut floor = "#".repeat(WIDTH);
    match part {
        Part::None => {}
        Part::Spring(at) => floor.replace_range(at..=at, "~"),
        Part::Wall(at) => air.replace_range(at..=at, "#"),
    }
    let start = format!("{}P{}", ".".repeat(START_COL), &air[START_COL + 1..]);
    let map = format!("{}{start}\n{floor}", format!("{air}\n").repeat(12));
    Level::parse(&map).unwrap()
}

/// What stands in the way, at which column. A second's run-up ends ten
/// columns after [`START_COL`].
enum Part {
    None,
    Spring(usize),
    Wall(usize),
}

/// [`measure`] as Lola on an empty floor.
fn lola(script: impl Fn(usize) -> Input) -> Measure {
    measure(Character::Lola, Part::None, |t, _| script(t))
}

/// Plays `script` for three seconds after a second's run-up and measures it. The
/// script's tick 0 is the end of the run-up and the start of the technique.
fn measure(who: Character, part: Part, script: impl Fn(usize, &World) -> Input) -> Measure {
    let mut world = World::with_character(runway(part), who);
    let mut events = Vec::new();
    for _ in 0..120 {
        world.step(&RUN, &mut events);
    }
    let start = world.player().feet();
    let mut left_at = start.x;
    let (mut covered, mut flight, mut rise) = (None, 0.0_f32, 0.0_f32);
    let mut speeds = Vec::new();
    for t in 0..360 {
        let input = script(t, &world);
        world.step(&input, &mut events);
        let player = world.player();
        let feet = player.feet();
        if player.on_ground() {
            left_at = feet.x;
        }
        if player.on_ground() && !player.is_dashing() {
            covered.get_or_insert((feet.x - start.x).abs());
        } else {
            covered = None;
        }
        flight = flight.max((feet.x - left_at).abs());
        rise = rise.max(start.y - feet.y);
        speeds.push(player.velocity().x.abs());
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
        lola(|t| jump_at(0, t)),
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
        lola(|t| Input {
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
        lola(|t| Input {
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
    check(
        "spring",
        measure(Character::Lola, Part::Spring(START_COL + 12), |_, _| RUN),
        [
            305.0..=335.0,
            245.0..=270.0,
            205.0..=230.0,
            330.0..=330.0,
            330.0..=330.0,
            330.0..=330.0,
            0.0..=0.0,
        ],
    );
    check(
        "dash into a wall and rebound",
        measure(Character::Lola, Part::Wall(START_COL + 15), |t, world| {
            let mut input = Input {
                dash_pressed: t == DASH_AT,
                ..jump_at(0, t)
            };
            if world.player().can_rebound() {
                input.jump_pressed = true;
            }
            // Away from the wall once off it.
            if world.player().facing() == Facing::Left {
                (input.left, input.right) = (true, false);
            }
            input
        }),
        [
            110.0..=130.0,
            145.0..=170.0,
            205.0..=235.0,
            480.0..=480.0,
            445.0..=465.0,
            330.0..=330.0,
            60.0..=85.0,
        ],
    );
    check(
        "bounce",
        measure(Character::Nico, Part::None, |t, world| {
            let player = world.player();
            let low = START_ROW as f32 * TILE - player.feet().y < 40.0;
            let due = t > 20 && player.velocity().y > 0.0 && low && player.jump_buffer == 0;
            Input {
                jump_pressed: t == 0 || due && t < FIRST_LANDING,
                ..jump_at(0, t)
            }
        }),
        [
            460.0..=510.0,
            245.0..=275.0,
            180.0..=200.0,
            330.0..=330.0,
            330.0..=330.0,
            330.0..=330.0,
            0.0..=0.0,
        ],
    );
}
