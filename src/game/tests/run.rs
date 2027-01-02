//! Fate runs: the gate of phase 5 (`openspec`: rooms, runs).

use super::reach::{can_reach, explore};
use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::chance::Stream;
use crate::game::level::Rules;
use crate::game::run::{before_a_choice, Dressing, Kind, Node, Pack, Plan, Room, Rooms};
use std::collections::{BTreeMap, HashSet};
use std::time::Instant;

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
        for kind in before_a_choice() {
            let fit = |room: &&Room| room.kind == kind && room.suits(party) && room.is_fork();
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

#[test]
fn a_thousand_seeds_make_sound_runs() {
    let rooms = Rooms::shipped();
    let start = Instant::now();
    for seed in 0..1000 {
        for party in parties() {
            let plan = Plan::draw(&rooms, seed, party);
            plan.check().unwrap();
            assert!((9..=12).contains(&plan.stages()));
            let forks = plan.nodes.iter().filter(|n| n.next.len() == 2);
            assert!(forks.count() >= 1, "seed {seed}: no choice to make");
        }
    }
    println!("RUN 3000 plans in {:?}", start.elapsed());
}

#[test]
fn the_same_seed_makes_the_same_run() {
    let rooms = Rooms::shipped();
    let party = Party::alone(Character::Lola);
    let text = |seed| format!("{:?}", Plan::draw(&rooms, seed, party));
    for seed in [0, 1, 42, u64::MAX] {
        assert_eq!(text(seed), text(seed));
    }
    assert_ne!(text(1), text(2));
}

/// Seeds are shared between players: a run may only change with the rooms or the director,
/// never with the machine.
#[test]
fn a_seed_is_the_same_run_everywhere() {
    let plan = Plan::draw(&Rooms::shipped(), 42, Party::alone(Character::Nico));
    let line = |n: &Node| {
        let rules = n.level.rules();
        let foes: Vec<_> = n.level.enemy_spawns().iter().map(|e| e.kind).collect();
        let coins = n.level.coin_cells().len();
        assert!(rules.adaptive);
        format!(
            "{} {:?} {foes:?} {coins} {:?} {:x}",
            n.room.key, rules.theme, n.next, n.seed
        )
    };
    let run: Vec<_> = plan.nodes.iter().map(line).collect();
    assert_eq!(
        run,
        [
            "threshold Glacier [] 6 [1] d6e8feb86659fdb9",
            "islands Glacier [Bat, Bat, Bat] 1 [2] add1fd70ccb3fb0c",
            "treasury Glacier [] 12 [3, 4] 84bafc29330df893",
            "stepping-planks Glacier [] 4 [5] 5ba3fae19967f666",
            "doubt Glacier [Hopper] 8 [5] 328cf999ffc1f3f5",
            "patrol Glacier [Bat, Hedgehog, Walker] 1 [6] 975f852661bf158",
            "cellar Meadow [] 17 [7] e05ef70acc75ef2f",
            "ferry Meadow [] 4 [8] b747f5c332cfecb2",
            "camp Meadow [] 6 [9] 8e30f47b9929ea01",
            "king Meadow [] 0 [10] 6519f333ff83e794",
            "daylight Meadow [] 10 [] 3c02f1ec65dde57b"
        ]
    );
}

/// Every way through a run.
fn ways(plan: &Plan) -> Vec<Vec<&Node>> {
    fn from(plan: &Plan, at: usize) -> Vec<Vec<&Node>> {
        let node = &plan.nodes[at];
        if node.next.is_empty() {
            return vec![vec![node]];
        }
        let on = node.next.iter().flat_map(|&to| from(plan, to));
        on.map(|rest| [vec![node], rest].concat()).collect()
    }
    from(plan, 0)
}

#[test]
fn the_director_is_kinder_after_something_hard() {
    let rooms = Rooms::shipped();
    let (mut hard, mut count) = ([0.0, 0.0], [0.0, 0.0]);
    let (mut traps, mut sparse) = ([0.0, 0.0], [0.0, 0.0]);
    for seed in 0..1000 {
        for way in ways(&Plan::draw(&rooms, seed, Party::both(Character::Nico))) {
            let fights: Vec<_> = way.iter().filter(|n| n.room.has('e')).collect();
            for pair in fights.windows(2) {
                let tension = pair[0].room.difficulty + pair[0].dressing.pack.hardness();
                // Side by side: nothing in between has let go.
                if pair[1].stage == pair[0].stage + 1 {
                    let tense = usize::from(tension >= 5);
                    hard[tense] += pair[1].dressing.pack.hardness() as f32;
                    traps[tense] += f32::from(u8::from(pair[1].dressing.traps));
                    sparse[tense] += pair[1].dressing.sparse as f32;
                    count[tense] += 1.0;
                }
            }
        }
    }
    let (calm, tense) = (hard[0] / count[0], hard[1] / count[1]);
    println!("RUN who waits: {calm:.2} after calm, {tense:.2} after something hard");
    assert!(
        count[1] > 100.0 && tense < calm - 0.1,
        "{calm} {tense} {count:?}"
    );
    let share = |of: [f32; 2]| (of[0] / count[0], of[1] / count[1]);
    let (traps, sparse) = (share(traps), share(sparse));
    assert!(traps.1 < traps.0 - 0.1, "{traps:?}");
    assert!(sparse.1 < sparse.0 - 0.1, "{sparse:?}");
}

#[test]
fn rooms_get_harder_along_a_run() {
    let rooms = Rooms::shipped();
    let (mut sum, mut count) = ([0, 0], [0, 0]);
    for seed in 0..500 {
        let plan = Plan::draw(&rooms, seed, Party::alone(Character::Lola));
        for node in plan.nodes.iter().filter(|n| n.room.kind == Kind::Encounter) {
            let late = usize::from(node.stage * 2 >= plan.stages());
            sum[late] += node.room.difficulty;
            count[late] += 1;
        }
    }
    let (early, late) = (sum[0] * 100 / count[0], sum[1] * 100 / count[1]);
    assert!(late > early + 20, "{early} {late}");
}

#[test]
fn what_is_drawn_in_a_room_says_nothing_of_the_next() {
    let rooms = Rooms::shipped();
    for seed in 0..100 {
        let plan = Plan::draw(&rooms, seed, Party::both(Character::Nico));
        let mut seeds: Vec<_> = plan.nodes.iter().map(|n| n.seed).collect();
        seeds.sort();
        seeds.dedup();
        assert_eq!(seeds.len(), plan.nodes.len());
        let other = Plan::draw(&rooms, seed + 100, Party::both(Character::Nico));
        assert!(other.nodes.iter().all(|n| !seeds.contains(&n.seed)));
    }
}

#[test]
fn a_run_repeats_itself_little() {
    let rooms = Rooms::shipped();
    for party in parties() {
        repeats_little(&rooms, party);
    }
}

fn repeats_little(rooms: &Rooms, party: Party) {
    let (mut twice, mut packs_again, mut pairs) = (0, 0, 0);
    let mut shared = 0.0;
    let keys = |seed| {
        let plan = Plan::draw(rooms, seed, party);
        let keys: Vec<String> = plan.nodes.iter().map(|n| n.room.key.clone()).collect();
        (keys, plan)
    };
    for seed in 0..500 {
        let (mut names, plan) = keys(seed);
        let (other, _) = keys(seed + 10_000);
        let common = names.iter().filter(|key| other.contains(key)).count();
        shared += common as f32 / names.len() as f32 / 500.0;
        names.sort();
        let count = names.len();
        names.dedup();
        twice += count - names.len();
        for way in ways(&plan) {
            let fights: Vec<_> = way.iter().filter(|n| n.room.has('e')).collect();
            for pair in fights.windows(2) {
                pairs += 1;
                let kinds = |n: &Node| -> HashSet<_> {
                    n.level.enemy_spawns().iter().map(|e| e.kind).collect()
                };
                packs_again += usize::from(kinds(pair[0]) == kinds(pair[1]));
            }
        }
    }
    println!("RUN repeated rooms {twice}, same pack {packs_again}/{pairs}, shared {shared:.2}");
    assert_eq!(twice, 0, "a room twice in one run");
    assert_eq!(packs_again, 0, "of {pairs}");
}

#[test]
fn every_room_is_met() {
    let rooms = Rooms::shipped();
    let mut met: BTreeMap<String, usize> = rooms.iter().map(|r| (r.key.clone(), 0)).collect();
    for seed in 0..400 {
        for node in Plan::draw(&rooms, seed, Party::both(Character::Lola)).nodes {
            *met.get_mut(&node.room.key).unwrap() += 1;
        }
    }
    println!("RUN {met:?}");
    assert!(met.values().all(|n| *n >= 10), "{met:?}");
}
