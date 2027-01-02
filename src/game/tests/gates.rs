//! Plates, gates and the room that needs both heroes (`openspec`: mechanisms).

use std::collections::{HashSet, VecDeque};

use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::replay::{first_difference, Recording};

const NOTHING: Input = Input {
    right: false,
    ..RIGHT
};
const LEFT: Input = Input {
    left: true,
    ..NOTHING
};
const WAIT: Input = Input {
    wait_pressed: true,
    ..NOTHING
};
const SWITCH: Input = Input {
    switch_pressed: true,
    ..NOTHING
};

/// A plate at column 2, a gate at 8 and another at 14.
const HALL: &str = "\
########.#####.#####
#.......H.....H....#
#P_.....H.....H....#
####################";

fn step(world: &mut World, input: Input) -> Vec<GameEvent> {
    let mut events = Vec::new();
    world.step(&input, &mut events);
    events
}

fn steps(world: &mut World, input: Input, n: u32) -> Vec<GameEvent> {
    (0..n).flat_map(|_| step(world, input)).collect()
}

fn enter(map: &str, party: impl Into<Party>) -> World {
    let level = Arc::new(Level::parse(map).unwrap());
    World::enter(level, party, Carry::default())
}

fn stand(world: &mut World, x: f32) {
    let character = world.player().character();
    world.player = Player::spawn_as(Vec2::new(x * TILE, 3.0 * TILE), character);
}

fn open(world: &World) -> Vec<bool> {
    let gates = world.level().gates();
    gates
        .iter()
        .map(|g| !world.level().is_solid(g.top.x, g.top.y))
        .collect()
}

#[test]
fn a_gate_is_a_column_of_cells() {
    let level = Level::parse(HALL).unwrap();
    let gate = |x| level::Gate {
        top: Cell::new(x, 1),
        height: 2,
    };
    assert_eq!(level.gates(), [gate(8), gate(14)]);
    let floating = Level::parse("P_.CG\n#.###").unwrap();
    assert!(matches!(
        floating.validate(),
        Err(LevelError::Unsupported {
            what: "a plate",
            ..
        })
    ));
}

#[test]
fn every_gate_is_open_while_nico_stands_on_a_plate() {
    let mut world = enter(HALL, Character::Nico);
    let whole = world.level().clone();
    steps(&mut world, NOTHING, 5);
    assert_eq!(open(&world), [false, false]);
    stand(&mut world, 2.5);
    let events = steps(&mut world, NOTHING, 10);
    assert_eq!(open(&world), [true, true]);
    let moved = |e: &&GameEvent| matches!(e, GameEvent::GateMoved { open: true, .. });
    assert_eq!(events.iter().filter(moved).count(), 2, "once each");
    // A jump lets go of it.
    let jump = Input {
        jump: true,
        jump_pressed: true,
        ..NOTHING
    };
    steps(&mut world, jump, 2);
    assert_eq!(open(&world), [false, false]);
    assert_eq!(*world.level(), whole, "as it was");
}

#[test]
fn lola_is_too_light_for_a_plate() {
    let mut world = enter(HALL, Character::Lola);
    stand(&mut world, 2.5);
    assert!(steps(&mut world, NOTHING, 30).is_empty());
    assert_eq!(open(&world), [false, false]);
}

#[test]
fn a_gate_waits_for_whoever_is_in_it() {
    // Lola, in the first gate when Nico lets go.
    let mut world = enter(HALL, Party::both(Character::Nico));
    stand(&mut world, 2.5);
    step(&mut world, WAIT);
    step(&mut world, SWITCH);
    stand(&mut world, 8.5);
    step(&mut world, NOTHING);
    let nico = &mut world.partner.as_mut().unwrap().hero;
    nico.body.x = 4.5 * TILE;
    steps(&mut world, NOTHING, 20);
    assert_eq!(open(&world), [true, true], "together");
    let before = world.player().feet();
    steps(&mut world, LEFT, 60);
    assert!(world.player().feet().x < before.x - TILE, "never caught");
    assert_eq!(open(&world), [false, false]);
}

#[test]
fn a_gate_waits_for_an_enemy_too() {
    let map = HALL.replace(".H....#", "wH....#").replacen("wH", ".H", 1);
    let mut world = enter(&map, Character::Nico);
    stand(&mut world, 2.5);
    step(&mut world, NOTHING);
    let gate = world.level().gates()[1].aabb();
    let inside = |w: &World| w.enemies().iter().any(|e| gate.overlaps(&e.aabb()));
    world.enemies[0].body.x = gate.left() + 4.0;
    stand(&mut world, 4.5);
    let mut held = 0;
    while inside(&world) {
        step(&mut world, NOTHING);
        assert!(open(&world)[1] || !inside(&world));
        held += 1;
        assert!(held < 600, "it walks out");
    }
    assert!(held > 0);
    steps(&mut world, NOTHING, 2);
    assert_eq!(open(&world), [false, false]);
}

/// Every cell joined to the start by air, in any direction: more than any hero can
/// reach, whatever they can do. Cracked blocks count as air; gates, if `gates`.
fn joined(level: &Level, gates: bool) -> HashSet<Cell> {
    let free = |c: Cell| {
        let inside = (0..level.width()).contains(&c.x) && (-1..level.height()).contains(&c.y);
        inside
            && match level.tile(c.x, c.y) {
                Tile::Cracked => true,
                Tile::Gate => gates,
                tile => !tile.is_solid(),
            }
    };
    let start = level.player_start();
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(c) = queue.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let next = Cell::new(c.x + dx, c.y + dy);
            if free(next) && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    seen
}

#[test]
fn neither_hero_finishes_the_duo_room_alone() {
    let level = lab::find("duo").unwrap();
    let goal = level.goal_cell().unwrap();
    assert!(!joined(&level, false).contains(&goal), "behind the gates");
    assert!(joined(&level, true).contains(&goal), "and nothing else");
    // Alone, a gate is open only while Nico stands on a plate: none is near
    // enough for him to be in the gate by the tick it closes.
    for y in 0..level.height() {
        for x in (0..level.width()).filter(|x| level.tile(*x, y) == Tile::Plate) {
            for gate in level.gates() {
                let (dx, below) = ((x - gate.top.x).abs(), y - gate.top.y - gate.height);
                assert!(dx > 2 || below >= 2, "plate at {x}, {y}");
            }
        }
    }
}

/// Nico slams his way to the plate and waits there; Lola goes through the gate.
fn play_duo(world: &World, bot: &mut Autopilot) -> Input {
    let player = world.player();
    if player.character() == Character::Lola {
        return bot.input(world);
    }
    if world.plate_under(player).is_some() {
        return if !world.partner_waits() {
            WAIT
        } else if world.can_switch() {
            SWITCH
        } else {
            NOTHING
        };
    }
    let (x, down) = (player.center().x / TILE, player.feet().y / TILE > 9.5);
    Input {
        right: if down { x < 14.5 } else { x < 8.3 },
        left: !down && x > 8.7,
        jump: true,
        jump_pressed: !down && player.on_ground() && (8.3..8.7).contains(&x),
        slam_pressed: player.velocity().y > 0.0,
        ..NOTHING
    }
}

#[test]
fn both_heroes_finish_the_duo_room_together() {
    let level = Arc::new(lab::find("duo").unwrap());
    let mut run = Recording::new(level, Party::both(Character::Nico), Carry::default());
    let mut bot = Autopilot::default();
    let world = run.record(60 * 120, |world| Some(play_duo(world, &mut bot)));
    assert_eq!(world.exit(), Some(Exit::Goal), "{:?}", world.player());
    assert_eq!(world.player().character(), Character::Lola);
    assert!(world.blocks_broken() > 0 && world.partner_waits());
    assert_eq!(world.lives(), world::START_LIVES);
    let hashes = run.hashes();
    assert_eq!(hashes.last(), Some(&world.state_hash()), "as it was played");
    assert_eq!(first_difference(&hashes, &run.hashes()), None);
}

#[test]
fn a_wide_gate_shuts_nobody_in() {
    let map = HALL
        .replace("H.....H", "HHH...H")
        .replace("#.#####.#", "#...###.#");
    let mut world = enter(&map, Party::both(Character::Nico));
    stand(&mut world, 2.5);
    step(&mut world, WAIT);
    step(&mut world, SWITCH);
    // In the middle column, when Nico is called.
    stand(&mut world, 9.5);
    step(&mut world, WAIT);
    steps(&mut world, NOTHING, 240);
    assert!(world.partner().unwrap().feet().x > 7.0 * TILE, "he came");
    assert!(open(&world).iter().all(|open| *open));
}

#[test]
fn a_lost_life_closes_the_gates_before_the_boss_looks_at_its_arena() {
    let map = "\
##########.##################
#.........H.................#
#.........H.................#
#P_C......H......K.......G..#
#############################";
    let mut world = enter(map, Character::Nico);
    let arena = world.boss().unwrap().arena();
    assert_eq!(arena.0, 11.0 * TILE);
    world.player = Player::spawn_as(Vec2::new(2.5 * TILE, 4.0 * TILE), Character::Nico);
    steps(&mut world, NOTHING, 5);
    assert!(world.gates_open());
    world.time_left_ticks = 1;
    while world.lives() == world::START_LIVES || world.player().is_dead() {
        step(&mut world, NOTHING);
    }
    assert_eq!(world.boss().unwrap().arena(), arena);
    assert!(!world.gates_open());
}

#[test]
fn a_plate_and_a_gate_have_their_place() {
    let valid = |map: &str| Level::parse(map).unwrap().validate();
    assert!(valid("w....\n_.PCG\n#####").is_ok(), "over a plate");
    for (map, which) in [
        ("P.CG\n##H#", "a checkpoint"),
        ("P_CG\n#~##", "a plate"),
        ("P_CG\n#H##", "a plate"),
    ] {
        assert!(
            matches!(valid(map), Err(LevelError::Unsupported { what, .. }) if what == which),
            "{map}"
        );
    }
}
