//! Two players, a hero each (`openspec`: party, two players).

use super::*;
use crate::game::party::{Partner, TETHER_X};
use crate::game::player::{DEATH_TICKS, INVULN_TICKS};
use crate::game::replay::{first_difference, Recording};
use crate::game::world::{MAX_HEARTS, START_LIVES};

const NOTHING: Input = Input {
    right: false,
    ..RIGHT
};
const ALL_KEYS: Pad = Pad {
    left: false,
    right: true,
    jump: true,
    jump_pressed: true,
    run: true,
    dash_pressed: true,
    familiar_pressed: true,
    slam_pressed: true,
};

const FLAT: &str = "\
........................................
........................................
........................................
........................................
....P..C.............................G..
########################################";
/// The height of its floor.
const FLOOR: f32 = 5.0 * TILE;

fn two(map: &str, lead: Character) -> World {
    let level = Arc::new(Level::parse(map).unwrap());
    World::enter(level, Party::two_players(lead), Carry::default())
}

fn second(pad: Pad) -> Input {
    Input {
        second: pad,
        ..NOTHING
    }
}

fn step(world: &mut World, input: Input) -> Vec<GameEvent> {
    let mut events = Vec::new();
    world.step(&input, &mut events);
    events
}

fn steps(world: &mut World, input: Input, n: u32) -> Vec<GameEvent> {
    (0..n).flat_map(|_| step(world, input)).collect()
}

/// Puts the second player's hero at (`x`, `y`), in the air if `falling`.
fn place(world: &mut World, x: f32, y: f32, falling: bool) {
    let hero = &mut world.partner.as_mut().unwrap().hero;
    let stood = hero.stood;
    *hero = Player::spawn_as(Vec2::new(x, y), hero.character());
    if falling {
        (hero.on_ground, hero.stood, hero.vel.y) = (false, stood, 300.0);
    }
}

fn joined(events: &[GameEvent]) -> usize {
    let is = |e: &&GameEvent| matches!(e, GameEvent::HelperJoined { .. });
    events.iter().filter(is).count()
}

#[test]
fn without_a_second_player_their_keys_do_nothing() {
    let level = Arc::new(Level::parse(FLAT).unwrap());
    for party in [Party::alone(Character::Lola), Party::both(Character::Nico)] {
        let run = |pad: Pad| {
            let mut run = Recording::new(Arc::clone(&level), party, Carry::default());
            run.inputs = vec![
                Input {
                    second: pad,
                    ..RIGHT
                };
                200
            ];
            run.hashes()
        };
        assert_eq!(first_difference(&run(ALL_KEYS), &run(Pad::NONE)), None);
    }
}

#[test]
fn each_player_moves_their_own_hero() {
    let mut world = two(FLAT, Character::Nico);
    let start = world.player().feet().x;
    let left = Pad {
        left: true,
        ..Pad::NONE
    };
    steps(
        &mut world,
        Input {
            second: left,
            ..RIGHT
        },
        30,
    );
    assert_eq!(world.player().character(), Character::Nico);
    assert!(world.player().feet().x > start + 10.0);
    assert!(world.partner().unwrap().feet().x < start - 10.0);

    // And nobody moves for the one who lets go.
    steps(&mut world, NOTHING, 300);
    assert!(world.partner().unwrap().feet().x < start - 10.0);
}

#[test]
fn switch_and_wait_are_for_one_player() {
    let mut world = two(FLAT, Character::Nico);
    let keys = Input {
        switch_pressed: true,
        wait_pressed: true,
        ..NOTHING
    };
    assert!(!world.can_switch());
    assert!(steps(&mut world, keys, 5).is_empty());
    assert_eq!(world.player().character(), Character::Nico);
    assert!(!world.partner_waits());
}

#[test]
fn the_second_player_collects_stomps_and_finishes() {
    let map = FLAT.replace("....P..C......", "....P..C..o..w");
    let mut world = two(&map, Character::Nico);
    place(&mut world, 10.5 * TILE, FLOOR, false);
    step(&mut world, NOTHING);
    assert_eq!(world.coin_count(), 1);

    place(&mut world, 7.5 * TILE, FLOOR, false);
    step(&mut world, NOTHING);
    assert!(world.checkpoints()[0].activated());

    let prey = world.enemies()[0].aabb();
    place(&mut world, prey.center_x(), prey.top() - 4.0, true);
    let events = steps(&mut world, NOTHING, 4);
    let stomped = |e: &GameEvent| matches!(e, GameEvent::EnemyStomped { .. });
    assert!(events.iter().any(stomped));
    let partner = world.partner().unwrap();
    assert!(partner.velocity().y < 0.0, "up off it");
    assert_eq!(world.hearts(), MAX_HEARTS);

    world.player = Player::spawn(Vec2::new(30.0 * TILE, FLOOR));
    place(&mut world, 37.5 * TILE, FLOOR, false);
    step(&mut world, NOTHING);
    assert_eq!(world.status(), WorldStatus::Complete);
    assert_eq!(
        world.player().character(),
        Character::Nico,
        "in their place"
    );
}

#[test]
fn each_players_stomps_in_a_row_are_their_own() {
    let map = FLAT.replace("C......", "C...w.w");
    let mut world = two(&map, Character::Nico);
    let score = |world: &mut World, i: usize| {
        let before = world.score();
        let prey = world.enemies()[i].aabb();
        let partner = world.partner.as_mut().unwrap();
        partner.hero.body.x = prey.center_x() - partner.hero.body.w * 0.5;
        partner.hero.body.y = prey.top() - 4.0 - partner.hero.body.h;
        (partner.hero.vel.y, partner.hero.on_ground) = (300.0, false);
        while world.score() == before {
            step(world, NOTHING);
        }
        world.score() - before
    };
    let first = score(&mut world, 0);
    assert!(world.player().on_ground(), "who stands breaks no chain");
    assert_eq!(score(&mut world, 1), 2 * first);
}

/// A pit from column 12 on.
const PIT: &str = "\
........................................
........................................
........................................
........................................
....P..C.............................G..
############.....#######################";

#[test]
fn a_fall_costs_a_heart_whoever_falls() {
    for first_falls in [true, false] {
        let mut world = two(PIT, Character::Nico);
        steps(&mut world, NOTHING, 5);
        let stands = Vec2::new(9.0 * TILE, FLOOR);
        let mut falls = Player::spawn_as(Vec2::new(14.5 * TILE, FLOOR), Character::Nico);
        falls.on_ground = false;
        if first_falls {
            place(&mut world, stands.x, stands.y, false);
            world.player = falls;
        } else {
            world.player = Player::spawn(stands);
            place(&mut world, 14.5 * TILE, FLOOR, true);
        }
        let mut events = Vec::new();
        while joined(&events) == 0 {
            events.extend(step(&mut world, NOTHING));
        }
        assert_eq!(world.hearts(), MAX_HEARTS - 1);
        assert_eq!(world.lives(), START_LIVES);
        for hero in [world.player(), world.partner().unwrap()] {
            assert_eq!(hero.feet(), stands, "{first_falls}: {:?}", hero.character());
        }
        steps(&mut world, NOTHING, INVULN_TICKS);
        assert_eq!(world.hearts(), MAX_HEARTS - 1, "once");
    }
}

#[test]
fn who_falls_comes_back_to_a_floor_that_is_still_there() {
    // Both over the pit: each goes back to where the other last stood.
    let mut world = two(PIT, Character::Nico);
    world.hearts = 3;
    steps(&mut world, NOTHING, 2);
    let stood = world.player().feet();
    world.player.body.x = 13.0 * TILE;
    world.player.on_ground = false;
    world.player.coyote = 0;
    place(&mut world, 14.5 * TILE, FLOOR, true);
    let mut events = Vec::new();
    while joined(&events) == 0 {
        events.extend(step(&mut world, NOTHING));
    }
    steps(&mut world, NOTHING, 120);
    assert_eq!(world.hearts(), 1);
    assert_eq!(world.lives(), START_LIVES);
    assert_eq!(world.player().feet(), stood);
    assert_eq!(world.partner().unwrap().feet(), stood);

    // The other's last floor is gone: the checkpoint.
    let mut world = two(PIT, Character::Nico);
    world.player = Player::spawn(Vec2::new(14.5 * TILE, FLOOR));
    world.player.on_ground = false;
    world.player.vel.y = 300.0;
    let start = world.respawn_point();
    place(&mut world, 14.5 * TILE, FLOOR, true);
    world.partner.as_mut().unwrap().hero.stood = Vec2::new(14.5 * TILE, FLOOR);
    let mut events = Vec::new();
    while joined(&events) == 0 {
        events.extend(step(&mut world, NOTHING));
    }
    assert!([world.player(), world.partner().unwrap()]
        .iter()
        .any(|hero| hero.feet() == start));
}

#[test]
fn the_last_heart_is_everybodys() {
    for first_hurt in [true, false] {
        let mut world = two(PIT, Character::Lola);
        world.hearts = 1;
        place(&mut world, 9.0 * TILE, FLOOR, false);
        step(&mut world, NOTHING);
        if first_hurt {
            world.player.body.y = 7.0 * TILE;
        } else {
            place(&mut world, 9.0 * TILE, 8.0 * TILE, true);
        }
        let events = step(&mut world, NOTHING);
        let deaths = events.iter().filter(|e| **e == GameEvent::PlayerDied);
        assert_eq!(deaths.count(), 1);
        assert_eq!(world.lives(), START_LIVES - 1);
        assert!(world.player().is_dead() && world.partner().unwrap().is_dead());
        steps(&mut world, second(ALL_KEYS), DEATH_TICKS + 1);
        assert_eq!(world.hearts(), MAX_HEARTS);
        assert_eq!(world.lives(), START_LIVES - 1, "one life, not two");
        assert!(world.has_two_players());
        assert_eq!(world.player().character(), Character::Lola);
        let heroes = [world.player(), world.partner().unwrap()];
        assert!(heroes.iter().all(|h| !h.is_dead()));
    }
}

#[test]
fn a_screen_apart_the_second_hero_comes_back_for_free() {
    let mut world = two(FLAT, Character::Nico);
    let feet = world.player().feet();
    place(&mut world, feet.x + TETHER_X - 1.0, FLOOR, false);
    assert_eq!(joined(&steps(&mut world, NOTHING, 30)), 0);
    place(&mut world, feet.x + TETHER_X + 1.0, FLOOR, false);
    assert_eq!(joined(&step(&mut world, NOTHING)), 1);
    assert_eq!(world.partner().unwrap().feet(), feet);
    assert_eq!(world.hearts(), MAX_HEARTS);

    // In the air it waits for the landing.
    place(&mut world, feet.x + TETHER_X + 1.0, FLOOR - 40.0, true);
    assert_eq!(joined(&step(&mut world, NOTHING)), 0);
    assert_eq!(joined(&steps(&mut world, NOTHING, 30)), 1);

    // Up and down too, and with what is left of a hit.
    let high = format!("{}\n==========", "..........\n".repeat(3).trim_end());
    let map = format!(
        "{high}\n{}P.........\n##########",
        "..........\n".repeat(14)
    );
    let mut world = two(&map, Character::Nico);
    place(&mut world, 5.0 * TILE, 3.0 * TILE, false);
    world.partner.as_mut().unwrap().hero.invuln = 50;
    assert_eq!(joined(&step(&mut world, NOTHING)), 1);
    assert_eq!(world.partner.as_ref().unwrap().hero.invuln, 49);
}

#[test]
fn a_fall_far_from_the_other_costs_the_same() {
    // The first player stands more than the distance above the way out.
    let rows = "............\n".repeat(15);
    let map = format!("............\nP...........\n#####.......\n{rows}#####.......");
    let mut world = two(&map, Character::Nico);
    place(&mut world, 8.0 * TILE, 3.0 * TILE, true);
    let events = steps(&mut world, NOTHING, 240);
    assert_eq!(joined(&events), 1);
    assert_eq!(world.hearts(), MAX_HEARTS - 1);
}

#[test]
fn one_touch_costs_two_heroes_one_heart() {
    let map = FLAT.replace("....P..C......", "....P..C...w..");
    let mut world = two(&map, Character::Nico);
    let mut events = Vec::new();
    while !events.contains(&GameEvent::PlayerHurt) {
        events = step(&mut world, NOTHING);
    }
    assert_eq!(world.hearts(), MAX_HEARTS - 1);
    steps(&mut world, NOTHING, 20);
    assert_eq!(world.hearts(), MAX_HEARTS - 1);
}

#[test]
fn a_dash_ends_when_its_hero_is_taken_back_or_falls() {
    let dash = second(Pad {
        dash_pressed: true,
        ..Pad::NONE
    });
    let ended = |events: &[GameEvent]| {
        let is = |e: &GameEvent| matches!(e, GameEvent::DashEnded { .. });
        events.iter().any(is)
    };
    let mut world = two(FLAT, Character::Nico);
    let x = world.player().feet().x + TETHER_X - 2.0;
    place(&mut world, x, FLOOR, false);
    let events = steps(&mut world, dash, 3);
    assert_eq!(joined(&events), 1);
    assert!(ended(&events));

    let mut world = two(PIT, Character::Nico);
    // Across the pit, far from where the cat starts.
    world.player = Player::spawn(Vec2::new(20.0 * TILE, FLOOR));
    place(&mut world, 13.0 * TILE, 6.0 * TILE + 26.0, true);
    let partner = world.partner.as_mut().unwrap();
    partner.hero.coyote = 0;
    step(&mut world, dash);
    world.partner.as_mut().unwrap().hero.body.y = 6.0 * TILE + 1.0;
    let events = step(&mut world, NOTHING);
    assert_eq!(joined(&events), 1);
    assert!(ended(&events));
    let lola = world.partner().unwrap();
    assert!(lola.is_invulnerable(), "a moment to look around");
    let cat = world.familiar().unwrap().feet();
    assert!((cat.x - lola.feet().x).abs() < 2.0 * TILE, "with her cat");
}

#[test]
fn nobody_comes_back_into_a_closed_gate() {
    let map = PIT.replace("....P..C.", "....P..CH");
    let mut world = two(&map, Character::Nico);
    world.player.stood = Vec2::new(8.5 * TILE, FLOOR);
    world.player.on_ground = false;
    world.player.body.y -= 60.0;
    place(&mut world, 14.5 * TILE, 7.0 * TILE, true);
    let start = world.respawn_point();
    assert_eq!(joined(&step(&mut world, NOTHING)), 1);
    assert_eq!(world.partner().unwrap().feet(), start);
}

#[test]
fn a_fall_after_a_ride_goes_back_beside_the_other() {
    let map = "P...........\n##..---.....\n............\n............";
    let mut world = two(map, Character::Nico);
    let stood = world.player().feet();
    world.player.riding = Some(0);
    world.player.body.x = 5.0 * TILE;
    step(&mut world, NOTHING);
    let joins = Partner::join(Character::Lola, true, &world.player);
    world.partner = Some(joins);
    steps(&mut world, NOTHING, 5);
    assert_eq!(world.partner().unwrap().stood, stood);
}

#[test]
fn a_jelly_faces_the_nearest_hero_and_the_first_on_a_tie() {
    let map = FLAT.replace("C...............", "C...........h...");
    let faces = |one: f32, two_: f32| {
        let mut world = two(&map, Character::Nico);
        let x = world.enemies()[0].aabb().center_x();
        world.player = Player::spawn(Vec2::new(x + one * TILE, FLOOR));
        place(&mut world, x + two_ * TILE, FLOOR, false);
        steps(&mut world, NOTHING, 3);
        world.enemies()[0].facing()
    };
    assert_eq!(faces(4.0, -3.0), Facing::Left);
    assert_eq!(faces(3.0, -4.0), Facing::Right);
    assert_eq!(faces(3.0, -3.0), Facing::Right, "a tie");
    assert_eq!(faces(-3.0, 3.0), Facing::Left, "a tie");
}

#[test]
fn a_boss_leaves_who_stands_out_of_its_reach() {
    let map = FLAT.replace(
        "C.............................G",
        "C.....#..K.....#..............G",
    );
    for first_outside in [true, false] {
        let mut world = two(&map, Character::Nico);
        let boss = world.boss().unwrap().aabb().center();
        // Behind a wall, and the nearest.
        let (outside, inside) = (boss.x - 4.2 * TILE, boss.x + 4.8 * TILE);
        let (first, second) = if first_outside {
            (outside, inside)
        } else {
            (inside, outside)
        };
        world.player = Player::spawn(Vec2::new(first, FLOOR));
        place(&mut world, second, FLOOR, false);
        let events = steps(&mut world, NOTHING, 5);
        let woke = |e: &GameEvent| matches!(e, GameEvent::BossWoke { .. });
        assert!(events.iter().any(woke), "{first_outside}");
        assert_eq!(world.boss().unwrap().facing(), Facing::Right);
    }
}

#[test]
fn a_second_player_rises_off_a_stomp_by_their_own_key() {
    let map = FLAT.replace("C......", "C...w..");
    let speed = |input: Input| {
        let mut world = two(&map, Character::Nico);
        let prey = world.enemies()[0].aabb();
        place(&mut world, prey.center_x(), prey.top() - 4.0, true);
        loop {
            let events = step(&mut world, input);
            let stomped = |e: &GameEvent| matches!(e, GameEvent::EnemyStomped { .. });
            if events.iter().any(stomped) {
                return world.partner().unwrap().velocity().y;
            }
        }
    };
    let held = Pad {
        jump: true,
        ..Pad::NONE
    };
    let first_holds = Input {
        jump: true,
        ..NOTHING
    };
    assert!(speed(second(held)) < speed(NOTHING));
    assert_eq!(speed(first_holds), speed(NOTHING));
}

#[test]
fn once_the_first_player_is_out_the_second_takes_nothing() {
    let map = FLAT.replace("......G..", "..o...G..");
    let coin = 33.5 * TILE;
    for (first, coins) in [(20.5 * TILE, 1), (37.5 * TILE, 0)] {
        let mut world = two(&map, Character::Nico);
        world.player = Player::spawn(Vec2::new(first, FLOOR));
        place(&mut world, coin, FLOOR, false);
        step(&mut world, NOTHING);
        let over = world.status() == WorldStatus::Complete;
        assert_eq!((over, world.coin_count()), (coins == 0, coins));
    }
}

#[test]
fn a_plate_holds_the_distance_rule() {
    let map = FLAT.replace("....P..C.", "_...P..CH");
    let mut world = two(&map, Character::Nico);
    world.player = Player::spawn(Vec2::new(0.5 * TILE, FLOOR));
    place(&mut world, 30.0 * TILE, FLOOR, false);
    assert_eq!(joined(&steps(&mut world, NOTHING, 60)), 0);
    assert!(world.gates_open());
    steps(&mut world, RIGHT, 30);
    assert_eq!(world.partner().unwrap().character(), Character::Lola);
    assert!(world.partner().unwrap().feet().x < 5.0 * TILE, "he left it");
}

#[test]
fn a_boss_wakes_for_either_and_goes_for_the_nearest() {
    // The pit keeps the first player out of the arena.
    let map = PIT.replace(".............G", "K............G");
    let mut world = two(&map, Character::Nico);
    world.player = Player::spawn(Vec2::new(11.0 * TILE, FLOOR));
    let boss = world.boss().unwrap().aabb().center();
    steps(&mut world, NOTHING, 10);
    assert!(!world.boss().unwrap().is_fighting());
    world.partner.as_mut().unwrap().hero.invuln = 10_000;
    place(&mut world, boss.x - 3.0 * TILE, FLOOR, false);
    let events = steps(&mut world, NOTHING, 10);
    let woke = |e: &GameEvent| matches!(e, GameEvent::BossWoke { .. });
    assert!(events.iter().any(woke));

    // It turns to whoever is nearest: the second player, then the first.
    let boss = world.boss().unwrap().aabb().center();
    place(&mut world, boss.x + 2.0 * TILE, FLOOR, false);
    step(&mut world, NOTHING);
    assert_eq!(world.boss().unwrap().facing(), Facing::Right);
    world.player = Player::spawn(Vec2::new(boss.x - 2.0 * TILE, FLOOR));
    place(&mut world, boss.x + 5.0 * TILE, FLOOR, false);
    step(&mut world, NOTHING);
    assert_eq!(world.boss().unwrap().facing(), Facing::Left);
}

#[test]
fn the_cat_obeys_whoever_plays_lola() {
    let call = Pad {
        familiar_pressed: true,
        ..Pad::NONE
    };
    for lead in Character::ALL {
        let mut world = two(&FLAT.replace("P..C.", "P.oC."), lead);
        world.player.stood = world.player.feet();
        let others = match lead {
            Character::Nico => Input {
                familiar_pressed: true,
                ..NOTHING
            },
            Character::Lola => second(call),
        };
        let lolas = match lead {
            Character::Nico => second(call),
            Character::Lola => Input {
                familiar_pressed: true,
                ..NOTHING
            },
        };
        let sent = |events: &[GameEvent]| {
            let is = |e: &GameEvent| matches!(e, GameEvent::CatSent { .. });
            events.iter().any(is)
        };
        assert!(!sent(&step(&mut world, others)), "{lead:?}");
        assert!(sent(&step(&mut world, lolas)), "{lead:?}");
    }
}

#[test]
fn a_run_of_two_players_replays() {
    let level = Arc::new(Level::parse(PIT).unwrap());
    let party = Party::two_players(Character::Nico);
    let mut run = Recording::new(level, party, Carry::default());
    let mut t = 0;
    let world = run.record(900, |_| {
        t += 1;
        let pad = Pad {
            right: t % 200 < 150,
            left: t % 200 >= 170,
            jump: t % 90 < 30,
            jump_pressed: t % 90 == 0,
            dash_pressed: t % 70 == 0,
            ..Pad::NONE
        };
        Some(Input {
            right: t % 150 < 100,
            slam_pressed: t % 60 == 0,
            jump: t % 75 < 20,
            jump_pressed: t % 75 == 0,
            second: pad,
            ..NOTHING
        })
    });
    let hashes = run.hashes();
    assert_eq!(hashes.last(), Some(&world.state_hash()));
    assert_eq!(first_difference(&hashes, &run.hashes()), None);
    // Nothing of what the second player pressed is left out.
    run.inputs[400].second = ALL_KEYS;
    assert!(first_difference(&hashes, &run.hashes()).is_some());
}

#[test]
fn what_the_second_player_does_is_marked() {
    let map = FLAT.replace("....P..C......", "....P..C..o..w");
    let mut world = two(&map, Character::Nico);
    let prey = world.enemies()[0].aabb();
    place(&mut world, prey.center_x(), prey.top() - 4.0, true);
    let mut seen = [false; 3];
    for t in 0..400 {
        // Back to the coin, with a jump or two.
        let pad = Pad {
            left: t > 60 && world.coin_count() == 0,
            jump: t % 50 < 10,
            jump_pressed: t % 50 == 0,
            ..Pad::NONE
        };
        let mut second = false;
        for event in step(
            &mut world,
            Input {
                second: pad,
                ..NOTHING
            },
        ) {
            match event {
                GameEvent::SecondPlayer(acts) => {
                    assert_ne!(acts, second, "one after the other");
                    second = acts;
                }
                GameEvent::EnemyStomped { .. } => seen[0] |= second,
                GameEvent::CoinCollected { .. } => seen[1] |= second,
                GameEvent::Jumped => {
                    assert!(second, "the first player does not move");
                    seen[2] = true;
                }
                _ => {}
            }
        }
        assert!(!second, "closed before the step ends");
    }
    assert_eq!(seen, [true; 3]);
}
