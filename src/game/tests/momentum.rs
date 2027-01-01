//! Speed above the top speed is the player's: it decays, and nothing cuts it
//! at once (`openspec`: momentum).

use super::*;
use crate::game::character::{DASH_SPEED, DASH_TICKS};
use crate::game::player::{OVERSPEED_DECEL, RUN_SPEED};

const RUN: Input = Input { run: true, ..RIGHT };

fn lola(map: &str) -> World {
    World::with_character(Level::parse(map).unwrap(), Character::Lola)
}

/// A floor of `tile` under three rows of air, 60 tiles long.
fn floor(tile: &str) -> String {
    let sky = ".".repeat(60);
    format!("{sky}\n{sky}\nP{}\n{}", ".".repeat(59), tile.repeat(60))
}

fn step(world: &mut World, input: Input) {
    world.step(&input, &mut Vec::new());
}

/// Dashes to the last tick of a dash, with `held` keys.
fn dash(world: &mut World, held: Input) {
    step(
        world,
        Input {
            dash_pressed: true,
            ..held
        },
    );
    for _ in 1..DASH_TICKS {
        step(world, held);
    }
    assert!(!world.player().is_dashing(), "the dash is over");
}

#[test]
fn a_dash_ends_above_a_run_and_decays_to_it() {
    let mut world = lola(&floor("#"));
    dash(&mut world, RUN);
    let mut speed = world.player().velocity().x;
    assert_eq!(speed, DASH_SPEED);
    let mut ticks = 0;
    while speed > RUN_SPEED {
        step(&mut world, RUN);
        let now = world.player().velocity().x;
        assert!(now < speed, "slower every tick: {speed} then {now}");
        speed = now;
        ticks += 1;
    }
    assert_eq!(speed, RUN_SPEED);
    assert!(
        ticks > player::JUMP_BUFFER_TICKS,
        "time to use it: {ticks} ticks"
    );
    step(&mut world, RUN);
    assert_eq!(world.player().velocity().x, RUN_SPEED, "and no lower");
}

#[test]
fn letting_go_on_the_ground_brakes() {
    let mut world = lola(&floor("#"));
    dash(&mut world, Input::default());
    for _ in 0..40 {
        step(&mut world, Input::default());
    }
    assert_eq!(world.player().velocity().x, 0.0);
}

#[test]
fn letting_go_never_pays() {
    for (place, tile, in_the_air) in [
        ("on the ground", "#", false),
        ("on ice", "i", false),
        ("in the air", "#", true),
    ] {
        let mut held = lola(&floor(tile));
        if in_the_air {
            held.player.body.y -= 50.0;
            held.player.on_ground = false;
            held.player.coyote = 0;
        }
        dash(&mut held, RUN);
        let mut free = held.clone();
        for tick in 0..12 {
            step(&mut held, RUN);
            step(&mut free, Input::default());
            let (a, b) = (held.player().velocity().x, free.player().velocity().x);
            assert!(a > RUN_SPEED, "{place}: still fast at tick {tick}");
            assert!(a >= b, "{place}, tick {tick}: {a} held, {b} let go");
        }
    }
}

#[test]
fn a_stomp_at_dash_speed_keeps_it() {
    let mut world = lola(&floor("#").replacen("P.........", "P........w", 1));
    let mut events = Vec::new();
    world.step(&Input::default(), &mut events);
    // Just above the beetle, falling, as fast as a dash.
    let beetle = world.enemies[0].aabb();
    let player = &mut world.player;
    player.body.x = beetle.x - 8.0;
    player.body.y = beetle.top() - player.body.h - 4.0;
    player.on_ground = false;
    player.coyote = 0;
    player.vel = Vec2::new(DASH_SPEED, 400.0);
    let stomped = |e: &GameEvent| matches!(e, GameEvent::EnemyStomped { .. });
    while !events.iter().any(stomped) {
        let before = world.player().velocity().x;
        world.step(&RUN, &mut events);
        let after = world.player().velocity().x;
        assert!(before - after <= OVERSPEED_DECEL * TICK + 0.001);
        assert!(world.tick() < 20, "a stomp");
    }
    assert!(world.player().velocity().y < 0.0, "bounced");
    assert!(world.player().velocity().x > RUN_SPEED);
}

#[test]
fn a_dash_never_slows_its_hero() {
    let mut world = lola(&floor("#"));
    world.player.vel.x = DASH_SPEED + 100.0;
    let fast = Input {
        dash_pressed: true,
        ..RUN
    };
    step(&mut world, fast);
    assert!(world.player().is_dashing());
    assert!(world.player().velocity().x > DASH_SPEED);
}
