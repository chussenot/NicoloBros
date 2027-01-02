//! Fate runs: the gate of phase 5 (`openspec`: rooms, runs).

use super::reach::{can_reach, explore};
use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::chance::Stream;
use crate::game::level::Rules;
use crate::game::run::{Dressing, Kind, Pack, Room, Rooms};

fn parties() -> [Party; 3] {
    [
        Party::alone(Character::Nico),
        Party::alone(Character::Lola),
        Party::both(Character::Nico),
    ]
}

#[test]
fn every_room_loads_however_it_is_filled() {
    let rooms = Rooms::shipped();
    assert!(rooms.iter().count() >= 12);
    for room in rooms.iter() {
        for pack in Pack::ALL {
            for (traps, sparse, fork) in [(true, 1, true), (false, 2, false)] {
                let dressing = Dressing {
                    pack,
                    traps,
                    sparse,
                };
                for seed in 0..4 {
                    let mut stream = Stream::new(seed);
                    let filled = room.fill(&dressing, fork, Rules::default(), &mut stream);
                    let level = filled.unwrap_or_else(|err| panic!("{} {err}", room.key));
                    let forked = level.secret_cell().is_some();
                    assert_eq!(forked, fork && room.is_fork(), "{}", room.key);
                }
            }
        }
    }
}

#[test]
fn every_kind_has_rooms_for_everybody() {
    let rooms = Rooms::shipped();
    for party in parties() {
        for kind in Kind::ALL {
            let fit = |room: &&Room| room.kind == kind && room.suits(party);
            assert!(rooms.iter().any(|room| fit(&room)), "{kind:?} {party:?}");
        }
    }
}

#[test]
fn a_room_that_says_nonsense_is_refused() {
    let good = "name: X\nkind: rest\ndifficulty: 1\nthemes: cave\n\nPCG\n###";
    assert!(Room::parse("x", good).is_ok());
    for (from, to) in [
        ("kind: rest", "kind: party"),
        ("difficulty: 1", "difficulty: 4"),
        ("themes: cave", "themes: moon"),
        ("themes: cave", "themes:"),
        ("name: X", "nom: X"),
        ("name: X\n", ""),
        ("name: X", "name: X\nneeds: Zoe"),
        ("\n\n", "\n"),
        ("kind: rest", "kind: rest\nkind: fate"),
        ("PCG", "P?G"),
        ("PCG", "PC."),
    ] {
        let bad = good.replacen(from, to, 1);
        let said = Room::parse("x", &bad).expect_err(&bad).to_string();
        assert!(said.starts_with("rooms/x.txt: "), "{said}");
    }
    let bad = good.replace("rest", "party");
    let said = Room::parse("x", &bad).unwrap_err().to_string();
    assert!(said.contains("kind") && said.contains("party"), "{said}");
}

#[test]
fn every_file_is_a_room() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("rooms");
    let files = std::fs::read_dir(folder).unwrap();
    let mut files: Vec<_> = files.map(|f| f.unwrap().path()).collect();
    files.sort();
    let name = |f: &std::path::PathBuf| f.file_stem().unwrap().to_str().unwrap().to_owned();
    let files: Vec<String> = files.iter().map(name).collect();
    let mut listed: Vec<String> = Rooms::shipped().iter().map(|r| r.key.clone()).collect();
    listed.sort();
    assert_eq!(listed, files);
}

#[test]
fn slots_become_what_the_dressing_says() {
    let src = "name: X\nkind: rest\ndifficulty: 1\nthemes: cave\n\nPCe.t.rrrr.e.G\n##############";
    let room = Room::parse("x", src).unwrap();
    let filled = |pack, traps, sparse| {
        let dressing = Dressing {
            pack,
            traps,
            sparse,
        };
        let stream = &mut Stream::new(3);
        let level = room.fill(&dressing, false, Rules::default(), stream);
        level.unwrap()
    };
    for (pack, kind) in [
        (Pack::Beetles, EnemyKind::Walker),
        (Pack::Jellies, EnemyKind::Hopper),
        (Pack::Bats, EnemyKind::Bat),
        (Pack::Hedgehogs, EnemyKind::Hedgehog),
    ] {
        let level = filled(pack, true, 2);
        let foes: Vec<_> = level.enemy_spawns().iter().collect();
        assert!(foes.iter().all(|foe| foe.kind == kind), "{pack:?}");
        let columns: Vec<_> = foes.iter().map(|foe| foe.cell.x).collect();
        assert_eq!(columns, [2, 11]);
        assert_eq!(level.tile(4, 0), Tile::Spikes);
        let coins: Vec<_> = level.coin_cells().iter().map(|cell| cell.x).collect();
        assert_eq!(coins, [7, 9], "one in two");
    }
    let calm = filled(Pack::Mixed, false, 1);
    assert_eq!(calm.tile(4, 0), Tile::Air);
    assert_eq!(calm.coin_cells().len(), 4);
}

/// Whoever it suits, alone or not, whoever waits there and by either exit.
#[test]
fn the_bot_crosses_every_room() {
    let rooms = Rooms::shipped();
    let crosses = |room: &Room, party: Party, pack: Pack, second: bool| {
        let dressing = Dressing {
            pack,
            traps: true,
            sparse: 1,
        };
        let rules = Rules {
            adaptive: true,
            ..Rules::default()
        };
        let level = room
            .fill(&dressing, second, rules, &mut Stream::new(1))
            .unwrap();
        let mut world = World::enter(Arc::new(level), party, Carry::default()).with_seed(1);
        let mut bot = match second {
            true => Autopilot::for_secret(),
            false => Autopilot::default(),
        };
        while world.status() == WorldStatus::Playing && world.time_left_secs() > 200 {
            world.step(&bot.input(&world), &mut Vec::new());
        }
        let exit = if second { Exit::Secret } else { Exit::Goal };
        let what = format!("{} {party:?} {pack:?}", room.key);
        assert_eq!(
            world.exit(),
            Some(exit),
            "{what}, at {:?}",
            world.player().feet()
        );
        assert_eq!(world.lives(), world::START_LIVES, "{what}");
    };
    for room in rooms.iter() {
        for party in parties().into_iter().filter(|party| room.suits(*party)) {
            for pack in [Pack::Jellies, Pack::Hedgehogs] {
                crosses(room, party, pack, false);
                if room.is_fork() {
                    crosses(room, party, pack, true);
                }
            }
        }
    }
}

/// The bot does not change heroes; a player with Lola in front does.
#[test]
fn a_pair_led_by_the_other_hero_crosses_what_needs_one() {
    let rooms = Rooms::shipped();
    let mut tried = 0;
    for room in rooms.iter() {
        let Some(hero) = room.needs else { continue };
        let dressing = Dressing {
            pack: Pack::Beetles,
            traps: true,
            sparse: 1,
        };
        let level = room
            .fill(&dressing, false, Rules::default(), &mut Stream::new(1))
            .unwrap();
        let party = Party::both(hero.other());
        let mut world = World::enter(Arc::new(level), party, Carry::default());
        let switch = Input {
            switch_pressed: true,
            ..Input::default()
        };
        while world.player().character() != hero && world.tick() < 600 {
            world.step(&switch, &mut Vec::new());
        }
        let mut bot = Autopilot::default();
        while world.status() == WorldStatus::Playing && world.time_left_secs() > 200 {
            world.step(&bot.input(&world), &mut Vec::new());
        }
        assert_eq!(world.exit(), Some(Exit::Goal), "{}", room.key);
        tried += 1;
    }
    assert!(tried > 0);
}

/// At walking speed: both exits and every coin, without a dead end. The search rides no
/// platform and breaks no slab: in two rooms only the bot answers.
#[test]
fn a_human_can_reach_all_there_is() {
    for room in Rooms::shipped().iter() {
        if ["ferry", "cellar"].contains(&room.key.as_str()) {
            continue;
        }
        let dressing = Dressing {
            pack: Pack::Beetles,
            traps: true,
            sparse: 1,
        };
        let level = room
            .fill(&dressing, true, Rules::default(), &mut Stream::new(1))
            .unwrap();
        for hero in Character::ALL {
            let graph = explore(&level, hero, level.player_start());
            let goal = level.goal_cell().unwrap();
            let ways = [Some(goal), level.secret_cell()];
            for way in ways.into_iter().flatten() {
                assert!(
                    graph.reached.contains(&way),
                    "{} {hero:?} {way:?}",
                    room.key
                );
            }
            let back = can_reach(&graph, goal);
            let stuck: Vec<_> = graph.reached.difference(&back).collect();
            assert!(stuck.is_empty(), "{} {hero:?}: {stuck:?}", room.key);
            let coins = level.coin_cells().len();
            assert_eq!(graph.coins.len(), coins, "{} {hero:?}", room.key);
        }
    }
}
