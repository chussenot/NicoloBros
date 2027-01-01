//! Springs throw up whoever touches their top (`openspec`: level-parts).

use super::*;
use crate::game::character::DASH_SPEED;
use crate::game::player::{COYOTE_TICKS, JUMP_BUFFER_TICKS, RUN_SPEED};

const RUN: Input = Input { run: true, ..RIGHT };

/// Twelve rows of air over a floor with a spring at column `at`.
fn room(character: Character, at: usize) -> World {
    let sky = format!("{}\n", ".".repeat(40)).repeat(12);
    let mut floor = "#".repeat(40);
    floor.replace_range(at..=at, "~");
    let map = format!("{sky}P{}\n{floor}", ".".repeat(39));
    World::with_character(Level::parse(&map).unwrap(), character)
}

/// Plays `script` until a launch and back to the ground. Returns how high the
/// feet went above the floor, and the speed along the ground before and after.
fn launch(mut world: World, script: impl Fn(Option<u64>) -> Input) -> (f32, f32, f32) {
    let floor = world.player().feet().y;
    let (mut rise, mut speeds, mut since) = (0.0_f32, None, None);
    for _ in 0..600 {
        let before = world.player().velocity().x;
        let mut events = Vec::new();
        world.step(&script(since), &mut events);
        rise = rise.max(floor - world.player().feet().y);
        since = since.map(|t| t + 1);
        if speeds.is_none() && events.iter().any(|e| matches!(e, GameEvent::Sprung { .. })) {
            assert!(!world.player().is_dashing() && !world.player().on_ground());
            speeds = Some((before, world.player().velocity().x));
            since = Some(0);
        } else if since.is_some() && world.player().velocity().y > 0.0 {
            break;
        }
    }
    let (before, after) = speeds.expect("a launch");
    (rise, before, after)
}

#[test]
fn a_spring_throws_higher_than_a_jump_and_keeps_the_speed() {
    for character in Character::ALL {
        let (rise, before, after) = launch(room(character, 20), |_| RUN);
        // A held running jump rises 143 px (`docs/research/movement-lab.md`).
        assert!((200.0..240.0).contains(&rise), "{character:?}: {rise} px");
        assert_eq!(before, after);
    }
}

#[test]
fn falling_onto_a_spring_does_the_same() {
    for character in Character::ALL {
        let mut world = room(character, 4);
        world.player.body.y -= 200.0;
        world.player.on_ground = false;
        world.player.coyote = 0;
        world.player.vel.x = RUN_SPEED;
        let floor = 13.0 * TILE;
        let mut events = Vec::new();
        // In the middle of a chain of stomps.
        world.stomp_chain = 2;
        while !events.iter().any(|e| matches!(e, GameEvent::Sprung { .. })) {
            assert!(!world.player().on_ground(), "comes down on the spring");
            world.step(&RUN, &mut events);
        }
        assert_eq!(world.player().velocity().x, RUN_SPEED);
        let landed = |e: &GameEvent| matches!(e, GameEvent::Landed { .. });
        assert!(!events.iter().any(landed), "a launch is not a landing");
        assert_eq!(world.stomp_chain, 2, "the chain goes on");
        while world.player().velocity().y < 0.0 {
            world.step(&RUN, &mut events);
        }
        assert!(floor - world.player().feet().y > 200.0);
    }
}

#[test]
fn a_dash_onto_a_spring_ends_and_keeps_its_speed() {
    let dash = Input {
        dash_pressed: true,
        ..RUN
    };
    // Three tiles of dash, and the spring on the second.
    let (rise, _, after) = launch(room(Character::Lola, 2), |_| dash);
    assert!(rise > 200.0, "{rise}");
    assert_eq!(after, DASH_SPEED);
    // Jump pressed with the dash: it waits for its end, which is the launch.
    let eager = |_| Input {
        jump: true,
        jump_pressed: true,
        ..dash
    };
    assert_eq!(launch(room(Character::Lola, 2), eager).0, rise);
}

#[test]
fn a_jump_press_around_a_launch_changes_nothing() {
    let (plain, ..) = launch(room(Character::Nico, 20), |_| RUN);
    // Pressed some ticks after the launch, then let go at once or held.
    for late in 0..u64::from(COYOTE_TICKS.max(JUMP_BUFFER_TICKS)) + 2 {
        for held in [false, true] {
            let (rise, ..) = launch(room(Character::Nico, 20), |since| Input {
                jump: since == Some(late) || held && since > Some(late),
                jump_pressed: since == Some(late),
                ..RUN
            });
            assert_eq!(rise, plain, "{late} ticks late, held: {held}");
        }
    }
    // Pressed in the air before coming down on it.
    for early in 1..=JUMP_BUFFER_TICKS {
        let (mut pressed, mut free) = (falling(), falling());
        for tick in 0..90 {
            let due = tick + early == FALL_TICKS;
            pressed.step(
                &Input {
                    jump: due,
                    jump_pressed: due,
                    ..Input::default()
                },
                &mut Vec::new(),
            );
            free.step(&Input::default(), &mut Vec::new());
            if tick >= FALL_TICKS {
                assert_eq!(
                    pressed.player().feet(),
                    free.player().feet(),
                    "{early} early"
                );
                assert_eq!(pressed.player().velocity(), free.player().velocity());
            }
        }
    }
}

/// The tick on which [`falling`] meets the spring.
const FALL_TICKS: u32 = 31;

/// Nico above a spring, about to fall on it.
fn falling() -> World {
    let mut world = room(Character::Nico, 0);
    world.player.body.y -= 100.0;
    world.player.on_ground = false;
    world.player.coyote = 0;
    world
}

#[test]
fn the_fall_onto_the_spring_takes_what_the_tests_say() {
    let mut world = falling();
    let mut events = Vec::new();
    while events.is_empty() {
        world.step(&Input::default(), &mut events);
    }
    assert_eq!(world.tick(), u64::from(FALL_TICKS));
}
