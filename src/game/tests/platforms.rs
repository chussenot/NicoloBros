//! Moving platforms (`openspec`: level-parts).

use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::player::{DeathCause, PLAYER_H, WALK_SPEED};

/// The speed of a platform, px/s.
const GLIDE: f32 = 120.0;

fn world(map: &str) -> World {
    World::new(Level::parse(map).unwrap())
}

/// Nico standing on the level's first platform, at rest on it.
fn aboard(map: &str) -> World {
    let mut world = world(map);
    let (platform, at) = world.platforms().next().unwrap();
    let middle = at.x + platform.width() as f32 * TILE * 0.5;
    world.player.body.x = middle - world.player.body.w * 0.5;
    world.player.body.y = at.y - PLAYER_H;
    while world.player().riding.is_none() {
        step(&mut world, Input::default());
        assert!(world.tick() < 30, "boards it");
    }
    world.player.vel = Vec2::ZERO;
    world
}

fn step(world: &mut World, input: Input) {
    world.step(&input, &mut Vec::new());
}

fn platform(world: &World) -> Vec2 {
    world.platforms().next().unwrap().1
}

const ACROSS: &str = "\
....................
....................
....................
....................
.......---..........
....................
P...................
####################";

const UP: &str = "\
....................
....................
....................
....................
.......|||..........
....................
P...................
####################";

#[test]
fn a_path_stops_at_tiles_and_at_five() {
    let path = |map: &str| {
        let level = Level::parse(map).unwrap();
        let p = level.platforms()[0];
        assert_eq!(level.platforms().len(), 1);
        (p.before, p.width(), p.after)
    };
    assert_eq!(path("#.--......#\nP..........\n###########"), (1, 2, 5));
    assert_eq!(path("...--......\nP..........\n###########"), (3, 2, 5));
    assert_eq!(path("P.......\n...||...\n........\n....#..."), (1, 2, 1));
}

#[test]
fn it_sets_off_right_turns_and_comes_back() {
    let level = Level::parse(ACROSS).unwrap();
    let p = level.platforms()[0];
    let x = |clock| p.position(clock).x / TILE;
    assert_eq!((x(0), x(5 * 32), x(6 * 32)), (7.0, 12.0, 11.0));
    assert_eq!((x(15 * 32), x(20 * 32)), (2.0, 7.0));
    for clock in 0..2000 {
        assert_eq!(p.motion(clock).x.abs(), 1.0);
    }
}

#[test]
fn a_hero_standing_still_stays_at_the_same_place_on_it() {
    for map in [ACROSS, UP] {
        let mut world = aboard(map);
        let place = |w: &World| {
            let (at, feet) = (platform(w), w.player().feet());
            (feet.x - at.x, feet.y - at.y)
        };
        let boarded = place(&world);
        // More than a whole round trip.
        for _ in 0..1000 {
            step(&mut world, Input::default());
            assert_eq!(place(&world), boarded, "at tick {}", world.tick());
            assert!(world.player().on_ground());
        }
    }
}

#[test]
fn a_jump_takes_the_platforms_speed() {
    let jump = Input {
        jump: true,
        jump_pressed: true,
        ..Input::default()
    };
    let plain = {
        let mut world = world(ACROSS);
        step(&mut world, jump);
        world.player().velocity()
    };
    let mut across = aboard(ACROSS);
    step(&mut across, jump);
    let v = across.player().velocity();
    assert!((v.x - GLIDE).abs() < 0.01 && v.y == plain.y, "{v:?}");
    // Up gives, down takes nothing.
    let mut down = aboard(UP);
    step(&mut down, jump);
    assert_eq!(down.player().velocity(), plain);
    let mut up = aboard(UP);
    while platform(&up).y >= 4.0 * TILE {
        step(&mut up, Input::default());
    }
    step(&mut up, jump);
    assert_eq!(up.player().velocity(), Vec2::new(0.0, plain.y - GLIDE));
}

#[test]
fn walking_off_keeps_the_speed_and_landing_back_gives_it_up() {
    let mut world = aboard(ACROSS);
    while world.player().on_ground() {
        step(&mut world, RIGHT);
    }
    let speed = world.player().velocity().x;
    assert!(
        speed > WALK_SPEED + GLIDE - 20.0 && speed <= WALK_SPEED + GLIDE,
        "{speed}"
    );

    // A fall with the platform's own speed: standing still, once on it.
    let mut world = aboard(ACROSS);
    world.player.body.y -= 20.0;
    world.player.on_ground = false;
    world.player.coyote = 0;
    world.player.riding = None;
    world.player.vel.x = GLIDE;
    while !world.player().on_ground() {
        step(&mut world, Input::default());
    }
    assert_eq!(world.player().riding, Some(0));
    assert!(world.player().velocity().x.abs() < 40.0);
}

#[test]
fn heroes_pass_through_from_below() {
    let mut world = world(UP);
    let at = platform(&world);
    world.player.body.x = at.x + 20.0;
    let (mut passed, mut landed) = (false, false);
    for tick in 0..120 {
        step(
            &mut world,
            Input {
                jump: true,
                jump_pressed: tick == 0,
                ..Input::default()
            },
        );
        let (body, at) = (world.player().body, platform(&world));
        passed |= world.player().velocity().y < 0.0 && body.top() < at.y && body.bottom() > at.y;
        landed |= world.player().riding.is_some();
        assert!(passed || !landed, "through it first");
    }
    assert!(passed && landed, "then onto it");
}

#[test]
fn after_a_lost_life_they_wait_then_start_over() {
    let mut world = world(ACROSS);
    for _ in 0..100 {
        step(&mut world, Input::default());
    }
    let start = world.level().platforms()[0].position(0);
    world.player.die(DeathCause::Hit);
    let held = platform(&world);
    assert_ne!(held, start);
    while world.player().is_dead() {
        assert_eq!(platform(&world), held, "still during the death sequence");
        step(&mut world, Input::default());
    }
    assert_eq!(platform(&world), start);
}

#[test]
fn a_hero_is_never_pushed_into_a_tile() {
    // A wall beside the path, one tile higher; a ceiling over a rising one.
    let wall = "\
..............
..............
..........##..
....---.......
..............
P.............
##############";
    let ceiling = "\
..............
....#####.....
..............
.....|||......
..............
P.............
##############";
    for map in [wall, ceiling] {
        let mut world = aboard(map);
        let mut stopped = false;
        for _ in 0..1500 {
            let before = world.player().body;
            step(&mut world, Input::default());
            let body = world.player().body;
            let ((c0, c1), (r0, r1)) = (body.tile_cols(), body.tile_rows());
            let inside = (r0..=r1).any(|y| (c0..=c1).any(|x| world.level().is_solid(x, y)));
            assert!(!inside, "{body:?} at tick {}\n{map}", world.tick());
            stopped |= before == body || !world.player().on_ground();
        }
        assert!(stopped, "the tile was in the way\n{map}");
    }
}

#[test]
fn the_bot_rides_where_no_jump_goes() {
    let gap = ".".repeat(16);
    let row = |left: &str, right: &str| format!("{left}{gap}{right}\n");
    let map = [
        row("....", "....").repeat(8),
        row("P.C.", "..G.").replace("P.C.................", "P.C....---.........."),
        row("####", "####").repeat(3),
    ]
    .concat();
    let level = Arc::new(Level::parse(&map).unwrap());
    for character in Character::ALL {
        let mut world = World::enter(Arc::clone(&level), character, Carry::default());
        let mut bot = Autopilot::default();
        while world.status() == WorldStatus::Playing && world.time_left_secs() > 250 {
            let input = bot.input(&world);
            step(&mut world, input);
        }
        assert_eq!(world.exit(), Some(Exit::Goal), "{character:?}");
        assert_eq!(world.lives(), world::START_LIVES);
    }
}

#[test]
fn stepping_off_a_lift_at_the_top_is_no_hop() {
    let map = "\
..............
..............
..............
.......#######
.......#######
.......#######
.......#######
.......#######
....|||#######
.......#######
P......#######
##############";
    let mut world = aboard(map);
    // Against the ledge, and up with the lift from the bottom of its path.
    while platform(&world).y < 9.0 * TILE {
        step(&mut world, RIGHT);
    }
    while world.player().is_riding() {
        step(&mut world, RIGHT);
        assert!(world.player().on_ground(), "at tick {}", world.tick());
        assert!(world.tick() < 1000, "gets off");
    }
    for _ in 0..20 {
        step(&mut world, RIGHT);
        assert!(world.player().on_ground(), "at tick {}", world.tick());
    }
    assert_eq!(world.player().feet().y, 3.0 * TILE);
}

#[test]
fn a_platform_that_crosses_another_takes_nobody_off_it() {
    let map = "\
......................
......................
......................
#.---....---..........
......................
P.....................
######################";
    for first in [0, 1] {
        let mut world = aboard(map);
        world.player.riding = Some(first);
        let start = world.level().platforms()[first].position(world.tick() as u32);
        world.player.body.x = start.x + 40.0;
        let mut crossed = false;
        for _ in 0..1000 {
            step(&mut world, Input::default());
            assert_eq!(world.player().riding, Some(first), "tick {}", world.tick());
            let other = world.platforms().nth(1 - first).unwrap().1.x;
            crossed |= (world.player().feet().x - 48.0 - other).abs() < 16.0;
        }
        assert!(crossed, "they met");
    }
}

#[test]
fn a_bounce_keeps_the_platforms_speed_and_a_hit_does_not() {
    let mut world = aboard(ACROSS);
    world.player.bounce(false);
    step(&mut world, Input::default());
    let speed = world.player().velocity().x;
    assert!((speed - GLIDE).abs() < 5.0, "{speed}");

    let mut world = aboard(ACROSS);
    world.player.hurt(0.0);
    let knocked = world.player().velocity().x;
    step(&mut world, Input::default());
    assert!((world.player().velocity().x - knocked).abs() < 5.0);
}

#[test]
fn the_cat_joins_lola_on_it() {
    for map in [ACROSS, UP] {
        let mut world = World::with_character(Level::parse(map).unwrap(), Character::Lola);
        let (_, at) = world.platforms().next().unwrap();
        world.player.body.x = at.x + 40.0;
        world.player.body.y = at.y - PLAYER_H;
        for tick in 0..1000 {
            step(&mut world, Input::default());
            if tick > 60 {
                let (cat, lola) = (world.familiar().unwrap(), world.player());
                assert_eq!(cat.feet(), lola.feet(), "tick {tick}");
                assert_eq!(cat.anim(), FamiliarAnim::Sit);
            }
        }
    }
}
