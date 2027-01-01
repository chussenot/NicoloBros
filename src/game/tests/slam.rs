//! Nico's slam and cracked blocks, Lola's air control (`openspec`: heroes,
//! mechanisms).

use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::character::SLAM_SPEED;
use crate::game::player::{Player, INVULN_TICKS, RUN_SPEED};

const NOTHING: Input = Input {
    right: false,
    ..RIGHT
};
const SLAM: Input = Input {
    slam_pressed: true,
    ..NOTHING
};

/// A cracked floor over a room, with solid ground at both ends.
const ATTIC: &str = "\
............
............
............
............
P...........
###XXXX#####
#..........#
#.........G#
############";

fn world(map: &str, character: Character) -> World {
    World::with_character(Level::parse(map).unwrap(), character)
}

/// The hero in the air over column `col`, feet `up` px above row `row`'s top.
fn lift(world: &mut World, col: f32, row: f32, up: f32) {
    let player: &mut Player = &mut world.player;
    player.body.x = (col + 0.5) * TILE - player.body.w * 0.5;
    player.body.y = row * TILE - up - player.body.h;
    player.on_ground = false;
    player.coyote = 0;
    player.vel = Vec2::ZERO;
}

fn step(world: &mut World, input: Input) -> Vec<GameEvent> {
    let mut events = Vec::new();
    world.step(&input, &mut events);
    events
}

/// Steps with `first`, then nothing, until the hero stands. Every event.
fn fall(world: &mut World, first: Input) -> Vec<GameEvent> {
    let mut events = step(world, first);
    for _ in 0..240 {
        if world.player().on_ground() {
            return events;
        }
        events.extend(step(world, NOTHING));
    }
    panic!("never landed: {:?}", world.player());
}

fn broken(events: &[GameEvent]) -> usize {
    let is = |e: &&GameEvent| matches!(e, GameEvent::BlockBroken { .. });
    events.iter().filter(is).count()
}

#[test]
fn a_slam_goes_through_a_cracked_block() {
    let mut world = world(ATTIC, Character::Nico);
    lift(&mut world, 4.0, 5.0, 90.0);
    let before = world.state_hash();
    let events = fall(&mut world, SLAM);
    assert_eq!(broken(&events), 1);
    assert_eq!(world.player().feet().y, 8.0 * TILE, "in the room below");
    assert_eq!(world.level().tile(4, 5), Tile::Air);
    assert_eq!(
        world.level().tile(5, 5),
        Tile::Cracked,
        "its neighbour stays"
    );
    let landings = |e: &&GameEvent| matches!(e, GameEvent::Landed { .. });
    assert_eq!(events.iter().filter(landings).count(), 1, "one slam");
    assert!(!world.player().is_slamming());
    assert_ne!(world.state_hash(), before);
}

#[test]
fn between_two_cracked_blocks_both_break_and_ground_stops_it() {
    let mut pair = world(ATTIC, Character::Nico);
    lift(&mut pair, 4.5, 5.0, 60.0);
    assert_eq!(broken(&fall(&mut pair, SLAM)), 2);
    assert_eq!(pair.player().feet().y, 8.0 * TILE);

    let mut edge = world(ATTIC, Character::Nico);
    lift(&mut edge, 2.5, 5.0, 60.0);
    assert_eq!(broken(&fall(&mut edge, SLAM)), 1);
    assert_eq!(edge.player().feet().y, 5.0 * TILE, "half of it was ground");
}

#[test]
fn without_a_slam_the_block_holds() {
    for (character, input) in [(Character::Nico, NOTHING), (Character::Lola, SLAM)] {
        let mut world = world(ATTIC, character);
        lift(&mut world, 4.0, 5.0, 130.0);
        assert_eq!(broken(&fall(&mut world, input)), 0, "{character:?}");
        assert_eq!(world.player().feet().y, 5.0 * TILE);
        // Nor by pressing it while standing there.
        assert_eq!(broken(&step(&mut world, SLAM)), 0);
        assert!(!world.player().is_slamming());
    }
}

#[test]
fn a_broken_block_is_gone_from_its_own_world_only_and_back_after_a_lost_life() {
    let mut world = world(ATTIC, Character::Nico);
    let copy = world.clone();
    lift(&mut world, 4.0, 5.0, 60.0);
    fall(&mut world, SLAM);
    assert_eq!(copy.level().tile(4, 5), Tile::Cracked);
    let lives = world.lives();
    world.time_left_ticks = 1;
    for _ in 0..400 {
        step(&mut world, NOTHING);
    }
    assert_eq!(world.lives(), lives - 1);
    assert_eq!(world.player().feet(), world.respawn_point());
    assert_eq!(world.level(), copy.level(), "every block is back");
}

#[test]
fn a_slam_keeps_the_speed_along_the_ground() {
    let mut world = world(ATTIC, Character::Nico);
    lift(&mut world, 1.0, 5.0, 120.0);
    world.player.vel = Vec2::new(RUN_SPEED, -300.0);
    let held = Input {
        run: true,
        slam_pressed: true,
        ..RIGHT
    };
    step(&mut world, held);
    assert_eq!(world.player().velocity(), Vec2::new(RUN_SPEED, SLAM_SPEED));
}

#[test]
fn a_slam_gives_the_bounce_of_any_heavy_landing() {
    let rise = |input: Input, up: f32| {
        let mut world = world(ATTIC, Character::Nico);
        lift(&mut world, 1.0, 5.0, up);
        let mut events = step(&mut world, input);
        let mut pressed = false;
        for _ in 0..200 {
            let gap = 5.0 * TILE - world.player().feet().y;
            let now = !pressed && gap < 30.0;
            pressed |= now;
            let jump = Input {
                jump: pressed,
                jump_pressed: now,
                ..NOTHING
            };
            events.extend(step(&mut world, jump));
            if events
                .iter()
                .any(|e| matches!(e, GameEvent::Bounced { .. }))
            {
                return world.player().velocity().y;
            }
        }
        panic!("no bounce");
    };
    // From two tiles a plain fall is not heavy: the slam makes it so.
    assert_eq!(rise(SLAM, 64.0), rise(NOTHING, 128.0));
}

#[test]
fn a_slam_stomps_and_ends_there() {
    let map = ATTIC.replace("P...........", "P.......w...");
    let mut world = world(&map, Character::Nico);
    for _ in 0..10 {
        step(&mut world, NOTHING);
    }
    let at = world.enemies()[0].aabb();
    lift(&mut world, 0.0, 5.0, 90.0);
    world.player.body.x = at.center_x() - world.player.body.w * 0.5;
    let mut events = step(&mut world, SLAM);
    for _ in 0..12 {
        events.extend(step(&mut world, NOTHING));
    }
    let stomped = |e: &GameEvent| matches!(e, GameEvent::EnemyStomped { .. });
    assert!(events.iter().any(stomped));
    assert!(!world.player().is_slamming());
    assert!(world.player().velocity().y < 0.0);
}

#[test]
fn no_slam_during_a_stun_and_a_hit_ends_one() {
    let mut world = world(ATTIC, Character::Nico);
    lift(&mut world, 4.0, 5.0, 120.0);
    step(&mut world, SLAM);
    assert!(world.player().is_slamming());
    world.player.hurt(0.0);
    assert!(!world.player().is_slamming());
    assert_eq!(world.player.invuln, INVULN_TICKS);
    step(&mut world, SLAM);
    assert!(!world.player().is_slamming(), "stunned");
}

#[test]
fn lola_turns_round_sooner_in_the_air() {
    let ticks = |character| {
        let mut world = world(ATTIC, character);
        lift(&mut world, 6.0, 5.0, 150.0);
        world.player.vel = Vec2::new(-RUN_SPEED, -700.0);
        let right = Input { run: true, ..RIGHT };
        let back = |w: &World| w.player().velocity().x >= RUN_SPEED;
        (1..200)
            .find(|_| {
                step(&mut world, right);
                back(&world)
            })
            .unwrap()
    };
    let (nico, lola) = (ticks(Character::Nico), ticks(Character::Lola));
    assert!(lola * 4 < nico * 3, "{lola} ticks against {nico}");
}

#[test]
fn the_bot_slams_where_that_is_the_way() {
    let mut world = world(ATTIC, Character::Nico);
    let mut bot = Autopilot::default();
    for _ in 0..120 * 20 {
        let input = bot.input(&world);
        step(&mut world, input);
        if world.status() == WorldStatus::Complete {
            return;
        }
    }
    panic!("stuck at {:?}", world.player());
}
