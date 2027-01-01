//! Lola's wall rebound and Nico's bounce (`openspec`: hero-techniques).

use super::*;
use crate::game::character::{DASH_SPEED, REBOUND_TICKS};
use crate::game::physics::Facing;
use crate::game::player::{JUMP_BUFFER_TICKS, RUN_SPEED};

const RUN: Input = Input { run: true, ..RIGHT };
const PRESS: Input = Input {
    jump: true,
    jump_pressed: true,
    ..NOTHING
};
const HOLD: Input = Input {
    jump: true,
    ..NOTHING
};
const NOTHING: Input = Input {
    right: false,
    ..RIGHT
};

/// A shaft 20 rows high: walls at columns 0 and 7, or none on the right.
fn shaft(character: Character, right_wall: bool) -> World {
    let end = if right_wall { '#' } else { '.' };
    let air = format!("#......{end}............\n");
    let map = format!(
        "{}#P.....{end}............\n{}",
        air.repeat(19),
        "#".repeat(20)
    );
    World::with_character(Level::parse(&map).unwrap(), character)
}

/// Puts the hero in the air, moving at `vel`, at the middle of row 10.
fn throw(world: &mut World, x: f32, vel: Vec2) {
    world.player.body.x = x;
    world.player.body.y = 10.0 * TILE;
    world.player.on_ground = false;
    world.player.coyote = 0;
    world.player.vel = vel;
    world.player.facing = if vel.x < 0.0 {
        Facing::Left
    } else {
        Facing::Right
    };
}

fn step(world: &mut World, input: Input) -> Vec<GameEvent> {
    let mut events = Vec::new();
    world.step(&input, &mut events);
    events
}

fn rebounded(events: &[GameEvent]) -> bool {
    events
        .iter()
        .any(|e| matches!(e, GameEvent::Rebounded { .. }))
}

#[test]
fn a_wall_met_at_dash_speed_gives_it_back() {
    // From the tick after the wall to the last that counts, pushing on or not.
    for wait in 0..REBOUND_TICKS {
        for pushing in [RUN, NOTHING] {
            let mut world = shaft(Character::Lola, true);
            throw(&mut world, 4.0 * TILE, Vec2::ZERO);
            step(
                &mut world,
                Input {
                    dash_pressed: true,
                    ..RUN
                },
            );
            while world.player().is_dashing() {
                step(&mut world, RUN);
            }
            assert_eq!(world.player().velocity().x, 0.0, "stopped by the wall");
            for _ in 0..wait {
                step(&mut world, pushing);
            }
            assert!(rebounded(&step(&mut world, PRESS)), "after {wait} ticks");
            let v = world.player().velocity();
            assert_eq!(v.x, -DASH_SPEED, "after {wait} ticks");
            assert!(v.y < 0.0);
            assert_eq!(world.player().facing(), Facing::Left);
        }
    }
}

#[test]
fn a_slow_arrival_leaves_at_a_run_and_a_wall_left_behind_counts_for_a_while() {
    let left = Input {
        left: true,
        ..NOTHING
    };
    for (after, works) in [(REBOUND_TICKS - 1, true), (REBOUND_TICKS, false)] {
        let mut world = shaft(Character::Lola, true);
        throw(&mut world, 7.0 * TILE - 22.0, Vec2::ZERO);
        step(&mut world, NOTHING);
        // Away from the wall, until nothing touches it, then on to `after` ticks.
        while world.player().aabb().right() + 0.5 >= 7.0 * TILE {
            step(&mut world, left);
        }
        for _ in 1..after {
            step(&mut world, left);
        }
        assert_eq!(rebounded(&step(&mut world, PRESS)), works, "{after}");
        if works {
            assert_eq!(world.player().velocity().x, -RUN_SPEED);
        }
    }
}

#[test]
fn a_wall_met_again_faster_gives_the_new_speed() {
    let mut world = shaft(Character::Lola, true);
    throw(&mut world, 7.0 * TILE - 22.0, Vec2::ZERO);
    for _ in 0..REBOUND_TICKS {
        step(&mut world, NOTHING);
    }
    // A few pixels off it, and back at dash speed.
    world.player.body.x -= 6.0;
    step(&mut world, NOTHING);
    world.player.vel.x = DASH_SPEED;
    step(&mut world, RUN);
    step(&mut world, RUN);
    assert!(rebounded(&step(&mut world, PRESS)));
    assert!(world.player().velocity().x < -RUN_SPEED - 100.0);
}

#[test]
fn a_press_meant_for_a_stomp_is_not_one_for_the_wall() {
    let mut world = shaft(Character::Lola, true);
    throw(&mut world, 7.0 * TILE - 22.0, Vec2::new(0.0, 300.0));
    // Both rebounds are spent: the stomp gives them back.
    world.player.rebounded = [true; 2];
    step(&mut world, PRESS);
    world.player.bounce(true);
    let rise = world.player().velocity().y;
    assert!(!rebounded(&step(&mut world, HOLD)));
    assert!(
        world.player().velocity().y < rise * 0.9,
        "the stomp's bounce"
    );
}

/// Presses jump whenever a wall is near, holding toward `dir`'s wall first and
/// the other after each rebound. Returns the sides that gave one.
fn rebounds(world: &mut World, always: Option<f32>) -> Vec<Facing> {
    let mut sides = Vec::new();
    while !world.player().on_ground() {
        let toward = always.unwrap_or_else(|| world.player().facing().sign());
        let near = world.player().wall.is_some();
        let input = Input {
            left: toward < 0.0,
            right: toward > 0.0,
            run: true,
            ..if near { PRESS } else { HOLD }
        };
        if rebounded(&step(world, input)) {
            sides.push(world.player().facing().flipped());
        }
        assert!(world.tick() < 1000, "comes down");
    }
    sides
}

#[test]
fn two_facing_walls_give_one_each() {
    let mut world = shaft(Character::Lola, true);
    throw(&mut world, 4.0 * TILE, Vec2::new(RUN_SPEED, -300.0));
    assert_eq!(
        rebounds(&mut world, None),
        [Facing::Right, Facing::Left],
        "and no third"
    );
    // Landing gives them back.
    throw(&mut world, 4.0 * TILE, Vec2::new(RUN_SPEED, -300.0));
    assert_eq!(rebounds(&mut world, None).len(), 2);
}

#[test]
fn a_single_wall_cannot_be_climbed() {
    let mut world = shaft(Character::Lola, false);
    throw(&mut world, 2.0 * TILE, Vec2::new(-RUN_SPEED, -300.0));
    assert_eq!(rebounds(&mut world, Some(-1.0)), [Facing::Left]);
}

#[test]
fn a_stomp_and_a_spring_give_the_rebounds_back() {
    let mut world = shaft(Character::Lola, true);
    world.player.rebounded = [true; 2];
    world.player.bounce(false);
    assert_eq!(world.player.rebounded, [false; 2]);

    let map = "....\n....\n....\n....\nP...\n~~~~";
    let mut world = World::with_character(Level::parse(map).unwrap(), Character::Lola);
    world.player.rebounded = [true; 2];
    let events = step(&mut world, NOTHING);
    assert!(events.iter().any(|e| matches!(e, GameEvent::Sprung { .. })));
    assert_eq!(world.player.rebounded, [false; 2]);
}

#[test]
fn nico_does_not_rebound() {
    let mut world = shaft(Character::Nico, true);
    throw(&mut world, 7.0 * TILE - 22.0, Vec2::ZERO);
    let mut free = world.clone();
    for _ in 0..JUMP_BUFFER_TICKS {
        assert!(!rebounded(&step(
            &mut world,
            Input {
                right: true,
                ..PRESS
            }
        )));
        step(&mut free, RIGHT);
        assert_eq!(world.player().velocity(), free.player().velocity());
    }
}

/// How high each of `jumps` jumps in a row goes, px. Each but the first is
/// pressed just before landing and held.
fn jumps_in_a_row(character: Character, jumps: usize) -> Vec<f32> {
    let mut world = shaft(character, false);
    world.player.body.x = 3.0 * TILE;
    let floor = world.player().feet().y;
    let mut heights = Vec::new();
    let mut top = 0.0_f32;
    step(&mut world, PRESS);
    while heights.len() < jumps {
        let height = floor - world.player().feet().y;
        top = top.max(height);
        let falling = world.player().velocity().y > 0.0;
        // At terminal speed a tick is 7.5 px: a few ticks before the floor.
        let due = falling && height < 40.0 && world.player().jump_buffer == 0;
        step(&mut world, if due { PRESS } else { HOLD });
        if world.player().on_ground() {
            heights.push(std::mem::take(&mut top));
        }
        assert!(world.tick() < 5000);
    }
    heights
}

#[test]
fn nicos_timed_jump_is_higher_and_does_not_grow() {
    let heights = jumps_in_a_row(Character::Nico, 6);
    assert!(heights[1] > heights[0] + TILE, "{heights:?}");
    assert!(heights[5] <= heights[2] + 0.01, "{heights:?}");
    assert!(heights[1] < 6.0 * TILE, "{heights:?}");
}

#[test]
fn lola_jumps_her_normal_height() {
    let heights = jumps_in_a_row(Character::Lola, 3);
    assert!((heights[1] - heights[0]).abs() < 1.0, "{heights:?}");
}

#[test]
fn a_late_press_or_a_light_landing_is_a_plain_jump() {
    let bounced = |e: &GameEvent| matches!(e, GameEvent::Bounced { .. });
    for (height, late, expected) in [(150.0, 0, true), (150.0, 1, false), (60.0, 0, false)] {
        let mut world = shaft(Character::Nico, false);
        world.player.body.y -= height;
        world.player.on_ground = false;
        world.player.coyote = 0;
        while !world.player().on_ground() {
            step(&mut world, NOTHING);
        }
        for _ in 0..late {
            step(&mut world, NOTHING);
        }
        let events = step(&mut world, PRESS);
        assert_eq!(events.iter().any(bounced), expected, "{height} px, {late}");
        assert!(world.player().velocity().y < 0.0, "a jump all the same");
    }
}
