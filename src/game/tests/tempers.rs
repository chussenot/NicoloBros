//! Tempers: the sorts of monsters of phase 6 (`openspec`: tempers).

use super::*;
use crate::game::enemy::{EnemyKind, EnemyState, WALKER_SPEED};
use crate::game::temper::{Temper, POST, WALKER_SIGHT};

/// A floor of 40 tiles, a beetle of this temper at column 20, and a hero at `hero`.
fn pen(temper: Temper, hero: i32, extra: &str) -> World {
    let mut row: Vec<char> = ".".repeat(40).chars().collect();
    (row[20], row[hero as usize]) = ('w', 'P');
    let row: String = row.into_iter().collect();
    let map = format!("{extra}\n{row}\n{}", "#".repeat(40));
    let level = Level::parse(&map).unwrap();
    let rules = level::Rules {
        adaptive: true,
        ..level.rules()
    };
    let level = Arc::new(level.with_rules(rules));
    let seed = (0..200).find(|&seed| {
        let world = World::enter(Arc::clone(&level), Character::Nico, Carry::default());
        world.with_seed(seed).enemies()[0].temper() == Some(temper)
    });
    World::enter(level, Character::Nico, Carry::default())
        .with_seed(seed.expect("every temper comes up"))
}

const EMPTY: &str = "........................................";

/// Where the beetle is after each of `steps`, in px from its post.
fn walk(world: &mut World, steps: usize, input: &Input) -> Vec<f32> {
    let home = world.enemies()[0].home().x;
    (0..steps)
        .map(|_| {
            world.player.invuln = 2;
            world.step(input, &mut Vec::new());
            world.enemies()[0].aabb().center_x() - home
        })
        .collect()
}

#[test]
fn a_hunter_comes_for_whoever_it_sees() {
    for hero in [15, 25] {
        let mut world = pen(Temper::Hunter, hero, EMPTY);
        walk(&mut world, 240, &Input::default());
        let gap = (world.enemies()[0].aabb().center_x() - world.player().center().x).abs();
        assert!(gap < 4.0 * TILE, "{hero}: {gap}");
    }
}

/// A walker of this temper at column 9 of `map`, whose hero stands still.
fn walker(temper: Temper, map: &str) -> World {
    let level = Level::parse(map).unwrap();
    let rules = level::Rules {
        adaptive: true,
        ..level.rules()
    };
    let level = Arc::new(level.with_rules(rules));
    let mut world = World::enter(level, Character::Nico, Carry::default());
    world.enemies[0].temper = Some(temper);
    world
}

/// How often it turns round while it walks for `steps`.
fn turns(world: &mut World, steps: usize) -> usize {
    let mut count = 0;
    let mut facing = world.enemies()[0].facing();
    for _ in 0..steps {
        walk(world, 1, &Input::default());
        let now = world.enemies()[0].facing();
        count += usize::from(now != facing);
        facing = now;
    }
    count
}

#[test]
fn nobody_sees_through_a_wall() {
    let wall = "......#.............\n...P..#..w..........\n####################";
    let open = "....................\n...P.....w..........\n####################";
    for temper in [Temper::Hunter, Temper::Mimic] {
        let far = |map: &str| {
            let mut world = walker(temper, map);
            // It walks away from a hero it cannot see, as any beetle does.
            world.enemies[0].facing = Facing::Right;
            let way = walk(&mut world, 120 * 4, &Input::default());
            way.into_iter().fold(0.0, f32::max)
        };
        assert!(far(wall) > 5.0 * TILE, "{temper:?}");
        if temper == Temper::Hunter {
            assert!(far(open) < 2.0 * TILE);
        }
    }
}

#[test]
fn a_hunter_walks_no_faster_than_others_and_does_not_shake_at_a_wall() {
    let open = "....................\n...P.....w..........\n####################";
    let mut world = walker(Temper::Hunter, open);
    let way = walk(&mut world, 90, &Input::default());
    let speed = (way[89] - way[59]).abs() / (30.0 * TICK);
    assert!((speed - WALKER_SPEED).abs() < 1.0, "{speed}");

    // The hero is above and behind a step it cannot climb: seen, out of reach.
    let step =
        "P...................\n#######.............\n#######.w...........\n####################";
    let mut world = walker(Temper::Hunter, step);
    assert!(turns(&mut world, 120 * 30) <= 60, "at most twice a second");
}

#[test]
fn a_walker_that_cannot_go_there_does_not_turn_there() {
    let level = Level::parse("P.#..\n#####").unwrap();
    let mut beetle = Enemy::spawn(0, EnemyKind::Walker, Cell::new(3, 0));
    beetle.facing = Facing::Right;
    beetle.body.x = 3.0 * TILE;
    beetle.turn(-1.0, &level);
    assert_eq!(beetle.facing(), Facing::Right, "a wall");
    let level = Level::parse("P....\n#..##").unwrap();
    beetle.turn(-1.0, &level);
    assert_eq!(beetle.facing(), Facing::Right, "a ledge");
    let level = Level::parse("P....\n#####").unwrap();
    beetle.turn(-1.0, &level);
    assert_eq!(beetle.facing(), Facing::Left);
}

#[test]
fn a_mimic_has_not_seen_the_key_pressed_now() {
    let open = "....................\n...P.....w..........\n####################";
    let keys = |left| Input {
        left,
        right: !left,
        ..Input::default()
    };
    let mut world = walker(Temper::Mimic, open);
    for _ in 0..600 {
        let (mut one, mut other) = (world.clone(), world.clone());
        walk(&mut one, 1, &keys(true));
        walk(&mut other, 1, &keys(false));
        let facing = |world: &World| world.enemies()[0].facing();
        assert_eq!(facing(&one), facing(&other));
        walk(&mut world, 1, &Input::default());
    }
}

#[test]
fn a_guardian_stays_near_its_post() {
    let mut world = pen(Temper::Guardian, 2, EMPTY);
    let way = walk(&mut world, 120 * 30, &Input::default());
    // It thinks twice a second: half a second of walking further, at most.
    assert!(way.iter().all(|x| x.abs() < POST + 2.0 * TILE));
    let both = |side: f32| way.iter().any(|x| x * side > 0.5 * TILE);
    assert!(both(1.0) && both(-1.0), "it paces");
}

#[test]
fn a_collector_stays_by_a_coin_until_it_is_taken() {
    let coin = ".................o......................";
    let mut world = pen(Temper::Collector, 2, coin);
    let way = walk(&mut world, 120 * 20, &Input::default());
    let coin = -3.0 * TILE;
    assert!(way[600..].iter().all(|x| (x - coin).abs() < 2.5 * TILE));
    world.take_coin(0, &mut Vec::new());
    let way = walk(&mut world, 120 * 10, &Input::default());
    assert!(way.iter().any(|x| (x - coin).abs() > 6.0 * TILE));
}

#[test]
fn a_gambler_changes_its_pace_and_nothing_else_does() {
    for temper in Temper::WALKERS {
        let mut world = pen(temper, 2, EMPTY);
        let way = walk(&mut world, 120 * 10, &Input::default());
        let mut paces: Vec<i32> = way
            .windows(2)
            .map(|pair| ((pair[1] - pair[0]).abs() * 1000.0).round() as i32 / 10)
            .filter(|pace| *pace > 2)
            .collect();
        paces.sort();
        paces.dedup();
        assert_eq!(
            paces.len() > 2,
            temper == Temper::Gambler,
            "{temper:?} {paces:?}"
        );
    }
}

#[test]
fn a_mimic_walks_the_way_you_walk() {
    for way in [1.0, -1.0] {
        let mut world = pen(Temper::Mimic, if way > 0.0 { 13 } else { 27 }, EMPTY);
        let input = Input {
            right: way > 0.0,
            left: way < 0.0,
            ..Input::default()
        };
        walk(&mut world, 90, &input);
        let sees = (world.player().center().x - world.enemies()[0].aabb().center_x()).abs();
        assert!(sees < WALKER_SIGHT);
        assert_eq!(world.enemies()[0].facing().sign(), way);
    }
}

#[test]
fn a_temper_is_for_life_and_never_walks_off_a_ledge() {
    let island = "P.........w.........\n#####...######...###";
    let level = Level::parse(island).unwrap();
    let rules = level::Rules {
        adaptive: true,
        ..level.rules()
    };
    let level = Arc::new(level.with_rules(rules));
    for seed in 0..40 {
        let enter =
            || World::enter(Arc::clone(&level), Character::Nico, Carry::default()).with_seed(seed);
        let mut world = enter();
        let temper = world.enemies()[0].temper();
        assert!(temper.is_some());
        walk(&mut world, 1200, &Input::default());
        assert_eq!(world.enemies()[0].state(), EnemyState::Walking);
        assert!(
            world.enemies()[0].aabb().bottom() <= TILE + 1.0,
            "{temper:?}"
        );
        // Nor with somebody in sight beyond the ledge.
        world.player = Player::spawn_as(Vec2::new(4.5 * TILE, TILE), Character::Nico);
        walk(&mut world, 1200, &Input::default());
        assert!(
            world.enemies()[0].aabb().bottom() <= TILE + 1.0,
            "{temper:?}"
        );
        world.time_left_ticks = 1;
        while world.lives() == world::START_LIVES || world.player().is_dead() {
            world.step(&Input::default(), &mut Vec::new());
        }
        assert_eq!(world.enemies()[0].temper(), temper);
    }
}

#[test]
fn the_campaign_has_no_tempers() {
    for def in Campaign::shipped().worlds.iter().flat_map(|w| &w.levels) {
        let world = World::new((*def.level).clone()).with_seed(3);
        assert!(world.enemies().iter().all(|e| e.temper().is_none()));
    }
    let bat = Temper::of(EnemyKind::Bat, 1, 1);
    assert_eq!(bat, None);
}

#[test]
fn a_hunter_does_not_shake_at_a_ledge() {
    let gap = "....................\nP....w..............\n########..##########";
    for hero in [10.5, 13.0] {
        let mut world = walker(Temper::Hunter, gap);
        world.player = Player::spawn_as(Vec2::new(hero * TILE, 2.0 * TILE), Character::Nico);
        let hunter = turns(&mut world, 120 * 30);
        let mut world = walker(Temper::Guardian, gap);
        world.enemies[0].temper = None;
        let any = turns(&mut world, 120 * 30);
        assert!(hunter <= any, "{hero}: {hunter} times, others {any}");
    }
}

#[test]
fn nobody_sees_through_a_floor_or_beyond_their_sight() {
    let turned = |map: &str, temper: Temper| {
        let mut world = walker(temper, map);
        world.enemies[0].facing = Facing::Right;
        walk(&mut world, 61, &Input::default());
        world.enemies()[0].facing() == Facing::Left
    };
    let coin = |x: usize, rows: [&str; 3]| {
        let mut row: Vec<char> = rows[0].chars().collect();
        row[x] = 'o';
        [&row.into_iter().collect::<String>(), rows[1], rows[2]].join("\n")
    };
    let floor = "##############################";
    let open = "..............................";
    let hero = "...P............w.............";
    let beetle = "P...............w.............";
    for (x, sees) in [(12, true), (5, false)] {
        let map = coin(x, [open, beetle, floor]);
        assert_eq!(turned(&map, Temper::Collector), sees, "a coin at {x}");
    }
    let wall = "P.............#.w.............";
    assert!(!turned(&coin(12, [open, wall, floor]), Temper::Collector));
    // Somebody above, on a floor or on planks.
    for (between, sees) in [("#", false), ("=", true)] {
        let above = "............P.................";
        let slab = between.repeat(14) + &".".repeat(16);
        let map = [above, &slab, &hero.replace('P', "."), floor].join("\n");
        assert_eq!(turned(&map, Temper::Hunter), sees, "through {between}");
    }
    let high = [
        "............P.................",
        "............=.................",
        open,
        open,
    ];
    let map = [&high[..], &[&hero.replace('P', "."), floor]]
        .concat()
        .join("\n");
    assert!(!turned(&map, Temper::Hunter), "too high");
}

#[test]
fn walkers_make_up_their_minds_twice_a_second_at_most() {
    let mut world = pen(Temper::Gambler, 2, EMPTY);
    let (mut last, mut changes, mut pace) = (0, 0, world.enemies()[0].pace);
    for tick in 0..120 * 60 {
        walk(&mut world, 1, &Input::default());
        let now = world.enemies()[0].pace;
        assert!((0.5..=1.75).contains(&now));
        if now != pace {
            assert!(changes == 0 || tick - last >= 60, "{} steps", tick - last);
            (last, changes, pace) = (tick, changes + 1, now);
        }
    }
    assert!(changes > 30);
}

#[test]
fn a_hunter_comes_for_the_second_player_too() {
    let open = "....................\n.P.......w..........\n####################";
    let level = walker(Temper::Hunter, open).level().clone();
    let party = Party::two_players(Character::Nico);
    let mut world = World::enter(Arc::new(level), party, Carry::default());
    world.enemies[0].temper = Some(Temper::Hunter);
    world.enemies[0].facing = Facing::Right;
    world.player = Player::spawn_as(Vec2::new(0.6 * TILE, 2.0 * TILE), Character::Nico);
    let lola = &mut world.partner.as_mut().unwrap().hero;
    *lola = Player::spawn_as(Vec2::new(16.0 * TILE, 2.0 * TILE), Character::Lola);
    walk(&mut world, 120 * 2, &Input::default());
    assert_eq!(world.enemies()[0].facing(), Facing::Right);
    let gap = world.partner.as_ref().unwrap().hero.center().x - world.enemies()[0].feet().x;
    assert!(gap < 4.0 * TILE, "{gap}");
}

#[test]
fn hedgehogs_have_tempers_and_jellies_none() {
    for id in 0..20 {
        assert!(Temper::of(EnemyKind::Hedgehog, id, 7).is_some());
        assert_eq!(Temper::of(EnemyKind::Hopper, id, 7), None);
    }
}
