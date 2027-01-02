//! Zones, and the chance behind them (`openspec`: chance, fate-zones).

use super::reach::{can_reach, explore};
use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::enemy::EnemyKind;
use crate::game::fate::{self, ZoneState, CLEARANCE, LOLA_SIGHT, NICO_SIGHT};
use crate::game::level::LevelError;
use crate::game::replay::Recording;

/// Two zones over a flat floor: planks at column 40, and a wall or nothing at 60.
fn hall() -> String {
    let mut rows = vec![".".repeat(80); 5];
    rows[2].replace_range(40..44, "1111");
    rows[4].replace_range(2..3, "P");
    rows[4].replace_range(60..61, "2");
    rows.push("#".repeat(80));
    rows.join("\n") + "\n\n1: = 3, ~ 2, ^ 1\n2: # 1, . 1\n"
}

fn level() -> Arc<Level> {
    Arc::new(Level::parse(&hall()).unwrap())
}

fn enter(party: impl Into<Party>, seed: u64) -> World {
    World::enter(level(), party, Carry::default()).with_seed(seed)
}

fn step(world: &mut World) -> Vec<GameEvent> {
    let mut events = Vec::new();
    world.step(&Input::default(), &mut events);
    events
}

/// Puts the played hero down with their centre `gap` px before the first zone, as
/// high as it is.
fn stand_before(world: &mut World, gap: f32) {
    let character = world.player().character();
    let at = Vec2::new(40.0 * TILE - gap, 3.0 * TILE);
    world.player = Player::spawn_as(at, character);
}

fn error(map: &str) -> String {
    Level::parse(map).unwrap_err().to_string()
}

#[test]
fn a_zone_is_cells_and_a_table() {
    let level = level();
    let [planks, wall] = level.zones() else {
        panic!("two zones")
    };
    assert_eq!(planks.cells().len(), 4);
    assert_eq!(wall.cells(), [Cell::new(60, 4)]);
    let shares = [(Tile::OneWay, 50), (Tile::Spring, 33), (Tile::Spikes, 17)];
    assert_eq!(planks.table().shares(), shares);
    assert_eq!(level.tile(40, 2), Tile::Air);
    assert_eq!(level.height(), 6, "the tables are no rows");
}

#[test]
fn a_bad_zone_is_refused_by_its_digit() {
    let map = "P1G\n###\n";
    assert!(error(map).contains("zone 1 has no table"));
    for table in [
        "1:",
        "1: = 0",
        "1: = 1001",
        "1: X 1",
        "1: = 1 ^ 2",
        "1: o 1",
    ] {
        assert!(
            error(&format!("{map}{table}")).contains("zone 1 needs"),
            "{table}"
        );
    }
    // An outcome shown at 0 %, and one shown twice.
    assert!(error(&format!("{map}1: ^ 1, # 1000")).contains("zone 1 needs"));
    assert!(error(&format!("{map}1: = 1, = 2")).contains("zone 1 needs"));
    assert!(error(&format!("{map}12: = 1")).contains("zone 1 is not alone"));
    // Everybody starts too near for it ever to be decided.
    let near = Level::parse("P..C...1...G\n############\n1: = 1").unwrap();
    let why = near.validate().unwrap_err().to_string();
    assert!(why.contains("zone 1 is less than 5 tiles"), "{why}");
    assert!(error(&format!("{map}1: = 1\n1: = 1")).contains("zone 1 has two tables"));
    assert!(error(&format!("{map}1: = 1\n2: = 1")).contains("zone 2 has two tables, or no cell"));
    assert!(matches!(
        Level::parse(&format!("{map}x: = 1")),
        Err(LevelError::Ragged { .. })
    ));
}

#[test]
fn a_platform_stays_out_of_a_zone() {
    let level = Level::parse("P.........\n..-...1...\n##########\n1: # 1").unwrap();
    assert_eq!(level.platforms()[0].after, 3);
}

#[test]
fn each_hero_resolves_a_zone_at_their_own_distance() {
    for (hero, sight) in [(Character::Nico, NICO_SIGHT), (Character::Lola, LOLA_SIGHT)] {
        let mut world = enter(hero, 1);
        stand_before(&mut world, sight + 4.0);
        assert!(step(&mut world).is_empty());
        assert_eq!(world.fate().zones()[0], ZoneState::Unobserved);

        stand_before(&mut world, sight - 4.0);
        let events = step(&mut world);
        let ZoneState::Observed(tile) = world.fate().zones()[0] else {
            panic!("{hero:?} sees it")
        };
        assert!(matches!(events[..], [GameEvent::ZoneObserved { .. }]));
        assert!((40..44).all(|x| world.level().tile(x, 2) == tile));
        assert_eq!(world.fate().zones()[1], ZoneState::Unobserved);
        assert!(step(&mut world).is_empty(), "once");
    }
}

#[test]
fn a_helper_looks_too() {
    let mut world = enter(Party::both(Character::Nico), 1);
    stand_before(&mut world, NICO_SIGHT + 40.0);
    step(&mut world);
    assert_eq!(world.fate().zones()[0], ZoneState::Unobserved);
    world.partner.as_mut().unwrap().hero = Player::spawn_as(world.player.feet(), Character::Lola);
    step(&mut world);
    assert_ne!(world.fate().zones()[0], ZoneState::Unobserved);
}

const SHAKE: Input = Input {
    shake_pressed: true,
    right: false,
    ..RIGHT
};

/// Nico 200 px before the first zone, which he sees, with `coins`.
fn before_planks(seed: u64, coins: u32) -> World {
    let mut world = enter(Character::Nico, seed);
    stand_before(&mut world, 200.0);
    step(&mut world);
    world.coin_count = coins;
    world
}

fn shake(world: &mut World) -> Vec<GameEvent> {
    let mut events = Vec::new();
    world.step(&SHAKE, &mut events);
    events
}

#[test]
fn a_shake_draws_again_for_a_rising_price() {
    let mut world = before_planks(1, 100);
    let mut seen = vec![world.fate().zones()[0]];
    let mut spent = 0;
    for n in 1..=8 {
        assert_eq!(world.fate().price(), fate::SHAKE_PRICE * n);
        spent += world.fate().price();
        let events = shake(&mut world);
        assert!(matches!(
            events[..],
            [GameEvent::Shaken, GameEvent::ZoneObserved { .. }]
        ));
        assert_eq!(world.coin_count, 100 - spent);
        let ZoneState::Observed(tile) = world.fate().zones()[0] else {
            panic!("still observed")
        };
        assert_eq!(world.level().tile(41, 2), tile);
        seen.push(world.fate().zones()[0]);
    }
    assert!(seen.iter().any(|state| *state != seen[0]));
    let unseen = world.fate().zones()[1];
    assert_eq!(unseen, ZoneState::Unobserved, "nobody has looked at it");
}

#[test]
fn a_refused_shake_costs_and_changes_nothing() {
    let refused = |mut world: World, why: &str| {
        let before = world.clone();
        assert_eq!(shake(&mut world), [GameEvent::ShakeRefused], "{why}");
        assert_eq!(world.fate(), before.fate(), "{why}");
        assert_eq!(world.coin_count, before.coin_count, "{why}");
        assert_eq!(world.level(), before.level(), "{why}");
    };
    refused(before_planks(1, 1), "too few coins");
    let mut exact = before_planks(1, 2);
    assert!(shake(&mut exact).contains(&GameEvent::Shaken));
    assert_eq!(exact.coin_count, 0);
    let mut early = enter(Character::Nico, 1);
    early.coin_count = 100;
    refused(early, "nothing observed");
    let mut fixed = before_planks(1, 100);
    let ZoneState::Observed(tile) = fixed.fate().zones()[0] else {
        panic!("seen")
    };
    fixed.fate.zones[0] = ZoneState::Anchored(tile);
    refused(fixed, "nothing loose");
    let mut monster = before_planks(1, 100);
    let beetle = Enemy::spawn(0, EnemyKind::Walker, Cell::new(41, 2));
    monster.enemies.push(beetle);
    refused(monster, "a monster is in it");

    // Seeds whose first zone can be stood on.
    let solid =
        |seed: &u64| before_planks(*seed, 0).fate().zones()[0] == ZoneState::Observed(Tile::OneWay);
    let seed = (0..50).find(solid).unwrap();
    let mut on = before_planks(seed, 100);
    on.player = Player::spawn_as(Vec2::new(41.0 * TILE, 2.0 * TILE), Character::Nico);
    step(&mut on);
    assert!(on.player().on_ground());
    refused(on, "he stands on it");
    let mut inside = before_planks(seed, 100);
    inside.player = Player::spawn_as(Vec2::new(41.0 * TILE, 3.5 * TILE), Character::Nico);
    inside.player.on_ground = false;
    refused(inside, "he is in it");

    let mut helper = World::enter(level(), Party::both(Character::Nico), Carry::default());
    helper = helper.with_seed(seed);
    stand_before(&mut helper, 200.0);
    step(&mut helper);
    helper.coin_count = 100;
    let partner = helper.partner.as_mut().unwrap();
    partner.hero = Player::spawn_as(Vec2::new(41.0 * TILE, 2.0 * TILE), Character::Lola);
    partner.wait = true;
    step(&mut helper);
    assert!(helper.partner().unwrap().on_ground());
    refused(helper, "the helper stands on it");
}

#[test]
fn a_slam_anchors_what_it_lands_beside() {
    let slam = |world: &mut World, x: f32, y: f32| {
        world.player = Player::spawn_as(Vec2::new(x * TILE, y * TILE), Character::Nico);
        world.player.on_ground = false;
        let press = Input {
            slam_pressed: true,
            ..Input::default()
        };
        let mut events = Vec::new();
        world.step(&press, &mut events);
        for _ in 0..40 {
            world.step(&Input::default(), &mut events);
        }
        let anchored = |e: &&GameEvent| matches!(e, GameEvent::ZoneAnchored { .. });
        events.iter().filter(anchored).count()
    };
    let wall = |world: &World| world.fate().zones()[1];
    let mut world = enter(Character::Nico, 2);
    world.coin_count = 10_000;
    // The second zone is at column 60, on the floor.
    assert_eq!(slam(&mut world, 55.0, 3.0), 0, "too far");
    assert_eq!(slam(&mut world, 57.9, 3.0), 0, "two tiles away");
    let ZoneState::Observed(tile) = wall(&world) else {
        panic!("he sees it")
    };
    assert_eq!(slam(&mut world, 59.2, 3.0), 1);
    assert_eq!(wall(&world), ZoneState::Anchored(tile));
    assert_eq!(slam(&mut world, 59.2, 3.0), 0, "once");

    // Nothing changes it: shakes beside another zone, or a lost life.
    stand_before(&mut world, 200.0);
    step(&mut world);
    for _ in 0..50 {
        assert!(shake(&mut world).contains(&GameEvent::Shaken));
        assert_eq!(wall(&world), ZoneState::Anchored(tile));
        assert_eq!(world.level().tile(60, 4), tile);
    }
    world.player.body.y = 40.0 * TILE;
    for _ in 0..600 {
        step(&mut world);
    }
    assert!(!world.player().is_dead());
    assert_eq!(wall(&world), ZoneState::Anchored(tile));
}

/// A hall where both zones have been seen from a distance, with coins.
fn both_seen(party: Party, seed: u64) -> World {
    let mut world = enter(party, seed);
    let lead = world.player().character();
    world.coin_count = 1000;
    for x in [34.0, 54.0] {
        world.player = Player::spawn_as(Vec2::new(x * TILE, 5.0 * TILE), lead);
        step(&mut world);
    }
    world.partner.as_mut().unwrap().wait = true;
    assert!(world
        .fate()
        .zones()
        .iter()
        .all(|z| matches!(z, ZoneState::Observed(_))));
    world
}

#[test]
fn a_shake_draws_every_loose_zone_from_the_fate_stream_alone() {
    let mut world = both_seen(Party::both(Character::Nico), 4);
    let before = world.fate().streams;
    let mut seen = [Vec::new(), Vec::new()];
    for _ in 0..12 {
        assert!(shake(&mut world).contains(&GameEvent::Shaken));
        for (seen, now) in seen.iter_mut().zip(world.fate().zones()) {
            seen.push(*now);
        }
    }
    for seen in seen {
        assert!(seen.iter().any(|state| *state != seen[0]));
    }
    let after = &world.fate().streams;
    assert_ne!(after.fate, before.fate);
    assert_eq!(
        (&after.world, &after.encounter, &after.enemy),
        (&before.world, &before.encounter, &before.enemy)
    );
}

#[test]
fn an_anchored_zone_does_not_hold_up_a_shake() {
    let mut world = both_seen(Party::both(Character::Nico), 4);
    world.fate.zones[1] = ZoneState::Anchored(Tile::Air);
    world.player = Player::spawn_as(Vec2::new(60.5 * TILE, 5.0 * TILE), Character::Nico);
    assert!(shake(&mut world).contains(&GameEvent::Shaken));
}

#[test]
fn a_partner_anchors_too() {
    let mut world = both_seen(Party::two_players(Character::Lola), 4);
    let nico = Player::spawn_as(Vec2::new(59.2 * TILE, 3.0 * TILE), Character::Nico);
    let partner = world.partner.as_mut().unwrap();
    (partner.hero, partner.hero.on_ground) = (nico, false);
    partner.hero.slamming = true;
    partner.hero.vel.y = 900.0;
    for _ in 0..60 {
        step(&mut world);
    }
    assert!(matches!(world.fate().zones()[1], ZoneState::Anchored(_)));
}

/// Whatever a partner was doing when the other player shook, no zone is drawn again
/// where they are within half a second.
#[test]
fn a_shake_never_surprises_the_other_player() {
    let (mut shaken, mut refused) = (0, 0);
    for (x, y, vx, vy) in [
        (41.5, 0.5, 0.0, 0.0),
        (41.5, 1.0, 0.0, -600.0),
        (41.5, 0.2, 0.0, 300.0),
        (34.0, 3.0, 480.0, 0.0),
        (36.0, 1.9, 480.0, 0.0),
        (47.0, 1.9, -330.0, 0.0),
        (54.0, 5.0, 330.0, 0.0),
        (51.0, 5.0, 480.0, 0.0),
        (30.0, 5.0, 210.0, 0.0),
        (59.0, 5.0, 0.0, 0.0),
    ] {
        for seed in 0..12 {
            let mut world = both_seen(Party::two_players(Character::Nico), seed);
            world.player = Player::spawn_as(Vec2::new(50.0 * TILE, 5.0 * TILE), Character::Nico);
            let lola = Player::spawn_as(Vec2::new(x * TILE, y * TILE), Character::Lola);
            let partner = world.partner.as_mut().unwrap();
            partner.hero = lola;
            partner.hero.vel = Vec2::new(vx, vy);
            partner.hero.on_ground = y == 5.0;
            let level = world.level().clone();
            if !shake(&mut world).contains(&GameEvent::Shaken) {
                refused += 1;
                continue;
            }
            shaken += 1;
            let ahead = Input {
                right: false,
                second: Pad {
                    right: vx > 0.0,
                    left: vx < 0.0,
                    run: true,
                    ..Pad::default()
                },
                ..RIGHT
            };
            for _ in 0..59 {
                world.step(&ahead, &mut Vec::new());
                let body = world.partner().unwrap().aabb();
                for (zone, state) in level.zones().iter().zip(world.fate().zones()) {
                    let loose = matches!(state, ZoneState::Observed(_));
                    assert!(
                        !(loose && zone.holds(std::iter::once(body))),
                        "{x} {y} {vx} {vy}"
                    );
                }
            }
        }
    }
    assert!(shaken >= 12 && refused >= 60, "{shaken} {refused}");
}

#[test]
fn a_zone_is_seen_half_a_second_before_it_is_touched() {
    // A hall to cross, and a shaft to fall down, with the zone at the end.
    let mut rows = vec![".".repeat(70); 90];
    rows[89].replace_range(0..1, "P");
    rows[89].replace_range(60..61, "1");
    rows[80].replace_range(30..31, "2");
    rows.push("#".repeat(70));
    let map = rows.join("\n") + "\n1: ^ 1\n2: ^ 1\n";
    let level = Arc::new(Level::parse(&map).unwrap());
    let run = Input { run: true, ..RIGHT };
    let dash = |t: u32| Input {
        dash_pressed: t.is_multiple_of(90),
        ..run
    };
    let slam = |t: u32| Input {
        slam_pressed: t == 1,
        ..Input::default()
    };
    type Hands<'a> = &'a dyn Fn(u32) -> Input;
    let still = |_| Input::default();
    let ways: [(&str, Character, usize, Hands); 6] = [
        ("run", Character::Nico, 0, &|_| run),
        ("run", Character::Lola, 0, &|_| run),
        ("dash", Character::Lola, 0, &dash),
        ("fall", Character::Nico, 1, &still),
        ("fall", Character::Lola, 1, &still),
        ("slam", Character::Nico, 1, &slam),
    ];
    for (way, hero, zone, hands) in ways {
        let mut world = World::enter(Arc::clone(&level), hero, Carry::default());
        if zone == 1 {
            world.player = Player::spawn_as(Vec2::new(30.5 * TILE, 2.0 * TILE), hero);
        }
        let area = level.zones()[zone].area();
        let mut seen = None;
        let touched = (0..1200).find(|&t| {
            world.step(&hands(t), &mut Vec::new());
            if seen.is_none() && world.fate().zones()[zone] != ZoneState::Unobserved {
                seen = Some(t);
            }
            world.player().aabb().overlaps(&area)
        });
        let warning = touched.unwrap_or_else(|| panic!("{way}, {hero:?}: {:?}", world.player()))
            - seen.expect("sees it");
        assert!(warning >= 60, "{way}, {hero:?}: {warning} ticks");
    }
}

#[test]
fn nothing_appears_upon_a_hero_or_just_under_them() {
    let wall = |world: &World| world.fate().zones()[1];
    let put = |world: &mut World, x: f32| {
        world.player = Player::spawn_as(Vec2::new(x, 5.0 * TILE), Character::Nico);
        step(world);
    };
    for seed in 0..8 {
        let mut world = enter(Character::Nico, seed);
        put(&mut world, 60.5 * TILE);
        assert_eq!(wall(&world), ZoneState::Unobserved, "he is in it");
        put(&mut world, 60.0 * TILE - CLEARANCE);
        assert_eq!(wall(&world), ZoneState::Unobserved, "he could jump back");
        put(&mut world, 59.0 * TILE - CLEARANCE);
        assert_ne!(wall(&world), ZoneState::Unobserved);
    }
}

#[test]
fn nothing_appears_upon_anybody_else() {
    let near = Vec2::new(52.0 * TILE, 5.0 * TILE);
    let inside = Vec2::new(60.5 * TILE, 5.0 * TILE);
    let waits = |mut world: World| {
        world.player = Player::spawn_as(near, world.player.character());
        step(&mut world);
        world.fate().zones()[1] == ZoneState::Unobserved
    };
    assert!(!waits(enter(Character::Nico, 1)), "nobody is in it");

    let mut monster = enter(Character::Nico, 1);
    let beetle = Enemy::spawn(0, EnemyKind::Walker, Cell::new(60, 4));
    monster.enemies.push(beetle);
    assert!(waits(monster));

    let mut queen = enter(Character::Nico, 1);
    let (kind, cell) = (BossKind::Bat, Cell::new(60, 4));
    queen.boss = Some(Boss::spawn(BossSpawn { kind, cell }, queen.level()));
    assert!(waits(queen));

    // Away is nowhere.
    let mut alone = enter(Party::both(Character::Nico), 1);
    let partner = alone.partner.as_mut().unwrap();
    (partner.hero, partner.away) = (Player::spawn_as(inside, Character::Lola), true);
    alone.player = Player::spawn_as(near, Character::Nico);
    alone.play_with_fate(&Input::default(), &mut Vec::new());
    assert_ne!(alone.fate().zones()[1], ZoneState::Unobserved);

    for played in [false, true] {
        let mut two = enter(
            Party {
                two_players: played,
                ..Party::both(Character::Nico)
            },
            1,
        );
        two.partner.as_mut().unwrap().hero = Player::spawn_as(inside, Character::Lola);
        assert!(waits(two), "played: {played}");
    }

    // Her cat trails behind her.
    let mut cat = enter(Character::Lola, 1);
    let lola = Player::spawn_as(inside, Character::Lola);
    cat.familiar = Some(Familiar::beside(&lola, cat.level()));
    assert!(waits(cat));
}

#[test]
fn a_monster_beside_the_cells_does_not_hold_a_zone() {
    let map = "P.........................\n..........1.#.w..#.1......\n##########################\n1: # 1";
    let mut world = World::new(Level::parse(map).unwrap());
    world.player = Player::spawn_as(Vec2::new(4.0 * TILE, 2.0 * TILE), Character::Nico);
    step(&mut world);
    assert_ne!(world.fate().zones()[0], ZoneState::Unobserved);
}

#[test]
fn height_counts_when_looking() {
    let high = ".".repeat(20) + "\n";
    let map = "1".to_owned() + &high[1..] + &high.repeat(20) + "P" + &high[1..] + &"#".repeat(20);
    let mut world = World::new(Level::parse(&(map + "\n1: # 1")).unwrap());
    step(&mut world);
    assert_eq!(
        world.fate().zones()[0],
        ZoneState::Unobserved,
        "20 tiles up"
    );
}

#[test]
fn a_boss_fights_clear_of_zones() {
    let hall = |cell: &str| {
        let map = format!(
            "{}\nP...........{cell}.......K.........\n{}",
            ".".repeat(30),
            "#".repeat(30)
        );
        Level::parse(&if cell == "1" {
            map + "\n1: # 1, . 1"
        } else {
            map
        })
        .unwrap()
    };
    let arena = |cell| {
        let level = hall(cell);
        Boss::spawn(level.boss_spawn().unwrap(), &level).arena()
    };
    assert_eq!(arena("1"), arena("#"), "it may become a wall");
    assert_ne!(arena("1"), arena("."));
}

#[test]
fn nobody_is_put_back_on_spikes() {
    let map = "P.^...\n######";
    let world = World::new(Level::parse(map).unwrap());
    assert!(world.is_footing(Vec2::new(4.5 * TILE, TILE)));
    assert!(!world.is_footing(Vec2::new(2.5 * TILE, TILE)));
}

#[test]
fn seeds_decide_and_every_outcome_comes_up() {
    let outcome = |seed| {
        let mut world = enter(Character::Lola, seed);
        stand_before(&mut world, 200.0);
        step(&mut world);
        world.fate().zones()[0]
    };
    let all: Vec<ZoneState> = (0..60).map(outcome).collect();
    for tile in [Tile::OneWay, Tile::Spring, Tile::Spikes] {
        assert!(all.contains(&ZoneState::Observed(tile)), "{tile:?}");
    }
    assert_eq!(all, (0..60).map(outcome).collect::<Vec<_>>());
}

#[test]
fn a_zone_stays_what_it_is_after_a_lost_life() {
    let mut world = enter(Character::Nico, 3);
    stand_before(&mut world, 200.0);
    step(&mut world);
    let (zones, tiles) = (world.fate().zones().to_vec(), world.level().clone());
    world.player.body.y = 40.0 * TILE;
    let mut lost = false;
    for _ in 0..600 {
        lost |= step(&mut world).contains(&GameEvent::PlayerDied);
    }
    assert!(lost && !world.player().is_dead());
    assert_eq!(world.fate().zones(), zones);
    assert_eq!(world.level(), &tiles);
}

#[test]
fn a_seeded_run_replays_and_another_seed_differs() {
    let run = |seed| {
        let mut run = Recording::new(level(), Character::Nico, Carry::default());
        run.seed = seed;
        run.carry.coins = 100;
        let world = run.record(900, |world| {
            // He jumps before the second zone, and slams beside it.
            let column = world.player().center().x / TILE;
            let hop = (57.5..61.0).contains(&column);
            let grounded = world.player().on_ground();
            Some(Input {
                shake_pressed: world.tick() % 200 == 199,
                slam_pressed: hop && !grounded && world.player().velocity().y > -500.0,
                jump: hop,
                jump_pressed: hop && grounded,
                run: true,
                ..RIGHT
            })
        });
        (run, world.fate().clone())
    };
    let (first, fate) = run(5);
    assert_eq!(first.hashes(), run(5).0.hashes());
    assert!(fate.price() > fate::SHAKE_PRICE, "a shake was paid for");
    let anchored = |zone: &ZoneState| matches!(zone, ZoneState::Anchored(_));
    assert!(fate.zones().iter().any(anchored), "{:?}", fate.zones());
    assert!((6..12).any(|seed| run(seed).1.zones() != fate.zones()));
}

#[test]
fn the_campaign_plays_the_same_whatever_the_seed() {
    let hops = |t: u32| Input {
        right: true,
        jump: t % 90 < 30,
        jump_pressed: t % 90 == 0,
        ..Input::default()
    };
    let campaign = Campaign::shipped();
    for def in campaign.worlds.iter().flat_map(|w| &w.levels) {
        assert!(def.level.zones().is_empty() && def.level.dice_cell().is_none());
        let enter = |seed| {
            let world = World::enter(Arc::clone(&def.level), Character::Nico, Carry::default());
            world.with_seed(seed)
        };
        let (mut one, mut two) = (enter(1), enter(2));
        for t in 0..1200 {
            one.step(&hops(t), &mut Vec::new());
            two.step(&hops(t), &mut Vec::new());
        }
        assert_eq!(one.fate(), enter(1).fate(), "nothing was drawn");
        two.fate = one.fate.clone();
        assert_eq!(one.state_hash(), two.state_hash());
    }
}

/// `level` with its zones decided in every way they can be.
pub(super) fn every_way(level: &Level) -> Vec<Level> {
    let mut all = vec![level.clone()];
    for (i, zone) in level.zones().iter().enumerate() {
        let shares = zone.table().shares();
        let fill = |level: &Level, tile| {
            let mut level = level.clone();
            level.fill_zone(i, tile);
            level
        };
        let decide = |level: &Level| {
            let ways = shares.iter().map(|(tile, _)| fill(level, *tile));
            ways.collect::<Vec<_>>()
        };
        all = all.iter().flat_map(decide).collect();
    }
    all
}

#[test]
fn the_lab_has_a_way_whatever_chance_decides_and_a_prize_for_a_few() {
    let level = lab::find("fate").unwrap();
    let ways = every_way(&level);
    assert_eq!(ways.len(), 27);
    for hero in Character::ALL {
        let mut prizes = 0;
        for way in &ways {
            let graph = explore(way, hero, way.player_start());
            let goal = way.goal_cell().unwrap();
            assert!(graph.reached.contains(&goal), "{hero:?}");
            let back = can_reach(&graph, goal);
            let stuck: Vec<_> = graph.reached.difference(&back).collect();
            assert!(stuck.is_empty(), "{hero:?}: dead ends {stuck:?}");
            prizes += usize::from(graph.coins.len() == level.coin_cells().len());
        }
        assert!((1..27).contains(&prizes), "{hero:?}: {prizes}");
    }
}

#[test]
fn the_bot_finishes_the_fate_lab_without_a_shake_or_an_anchor() {
    let level = Arc::new(lab::find("fate").unwrap());
    for hero in Character::ALL {
        for seed in 0..10 {
            let world = World::enter(Arc::clone(&level), hero, Carry::default());
            let (mut world, mut bot) = (world.with_seed(seed), Autopilot::default());
            let mut events = Vec::new();
            while world.status() == WorldStatus::Playing && world.time_left_secs() > 200 {
                let input = Input {
                    shake_pressed: false,
                    slam_pressed: false,
                    ..bot.input(&world)
                };
                world.step(&input, &mut events);
            }
            assert_eq!(world.exit(), Some(Exit::Goal), "{hero:?} {seed}");
            let fixed =
                |e: &GameEvent| matches!(e, GameEvent::Shaken | GameEvent::ZoneAnchored { .. });
            assert!(!events.iter().any(fixed));
        }
    }
}

#[test]
fn a_game_has_a_seed_and_each_level_entered_another() {
    /// The zones of the lab, seen from afar, in a game with this seed, `entries` levels in.
    fn zones(seed: u64, entries: usize) -> Vec<ZoneState> {
        let mut game = Game::with_level(lab::find("fate").unwrap());
        game.set_seed(seed);
        let start = Input {
            start_pressed: true,
            ..Input::default()
        };
        game.step(&start);
        for _ in 1..entries {
            game.enter_level();
        }
        let world = game.world.as_mut().unwrap();
        for column in [12, 24, 31] {
            let feet = Vec2::new(column as f32 * TILE, 8.0 * TILE);
            world.player = Player::spawn_as(feet, Character::Lola);
            step(world);
        }
        world.fate().zones().to_vec()
    }
    assert_eq!(zones(7, 1), zones(7, 1));
    assert!((8..20).any(|seed| zones(seed, 1) != zones(7, 1)));
    assert!((2..8).any(|entries| zones(7, entries) != zones(7, 1)));
}
