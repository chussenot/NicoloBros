//! Zones, and the chance behind them (`openspec`: chance, fate-zones).

use super::*;
use crate::game::enemy::EnemyKind;
use crate::game::fate::{ZoneState, CLEARANCE, LOLA_SIGHT, NICO_SIGHT};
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
    alone.look_at_zones(&mut Vec::new());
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
        let world = run.record(900, |_| Some(RIGHT));
        (run, world.fate().zones().to_vec())
    };
    let (first, zones) = run(5);
    assert_eq!(first.hashes(), first.hashes());
    assert!((6..12).any(|seed| run(seed).1 != zones));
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
