//! Every shipped level, proved twice: by the static check of `reach.rs`
//! (walking speed, no dead ends, every coin in reach) and by the bot, which
//! plays it through as each character, secret exit included. One test per
//! level, so they run side by side.

use super::reach::{can_reach, explore};
use super::*;
use crate::game::autopilot::Autopilot;

fn level(name: &str) -> Arc<Level> {
    let campaign = Campaign::shipped();
    let (w, l) = campaign.find(name).expect("a level of that name");
    Arc::clone(&campaign.worlds[w].levels[l].level)
}

/// Plays `level` to its end. Panics, saying where, if it is not left by
/// `exit` within the clock and the first life.
fn play(name: &str, level: &Arc<Level>, character: Character, exit: Exit) -> World {
    let mut world = World::enter(Arc::clone(level), character, Carry::default());
    let mut bot = match exit {
        Exit::Goal => Autopilot::default(),
        Exit::Secret => Autopilot::for_secret(),
    };
    let mut events = Vec::new();
    let mut hurts = 0;
    // Time to look around: the bot may use half the clock.
    let clock = level.rules().time_secs;
    while world.status() == WorldStatus::Playing
        && world.lives() == world::START_LIVES
        && world.time_left_secs() * 2 >= clock
    {
        world.step(&bot.input(&world), &mut events);
        hurts += events
            .drain(..)
            .filter(|e| *e == GameEvent::PlayerHurt)
            .count();
    }
    let p = world.player().aabb();
    let summary = format!(
        "{name} {character:?} {exit:?}: {:?} by {:?} after {:.1} s at tile ({}, {}), {} s left, \
         {hurts} hurts",
        world.status(),
        world.exit(),
        world.tick() as f32 * TICK,
        physics::tile_coord(p.center_x()),
        physics::tile_coord(p.bottom() - 1.0),
        world.time_left_secs(),
    );
    println!("{summary}");
    assert_eq!(world.exit(), Some(exit), "{summary}");
    world
}

fn check(name: &str) {
    let level = level(name);
    let played: Vec<World> = std::thread::scope(|s| {
        let mut runs = Vec::new();
        for character in Character::ALL {
            let level = &level;
            runs.push(s.spawn(move || play(name, level, character, Exit::Goal)));
            if level.secret_cell().is_some() {
                runs.push(s.spawn(move || play(name, level, character, Exit::Secret)));
            }
        }
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    for world in played {
        if level.boss_spawn().is_some() {
            assert!(world.goal_is_open(), "{name}: the boss was skipped");
        }
    }

    for character in Character::ALL {
        check_margins(name, &level, character);
    }
}

/// Everything in reach without techniques, and no dead end.
fn check_margins(name: &str, level: &Level, character: Character) {
    let graph = explore(level, character, level.player_start());
    let goal = level.goal_cell().expect("validated");
    let mut targets = vec![goal];
    targets.extend(level.checkpoint_cells());
    targets.extend(level.secret_cell());
    for target in targets {
        assert!(
            graph.reached.contains(&target),
            "{name} as {character:?}: {target:?} out of reach; furthest {:?}",
            graph.reached.iter().max_by_key(|c| c.x)
        );
    }
    let to_goal = can_reach(&graph, goal);
    let mut stuck: Vec<_> = graph.reached.difference(&to_goal).collect();
    stuck.sort_by_key(|c| (c.x, c.y));
    assert!(
        stuck.is_empty(),
        "{name} as {character:?}: dead ends: {stuck:?}"
    );
    let missed: Vec<Cell> = level
        .coin_cells()
        .iter()
        .enumerate()
        .filter(|(i, _)| !graph.coins.contains(i))
        .map(|(_, c)| *c)
        .collect();
    assert!(
        missed.is_empty(),
        "{name} as {character:?}: coins out of reach: {missed:?}"
    );
}

macro_rules! levels {
    ($($test:ident: $name:literal,)*) => {
        $(#[test]
        fn $test() {
            check($name);
        })*

        #[test]
        fn every_level_is_checked() {
            let checked = [$($name),*];
            let campaign = Campaign::shipped();
            for (w, world) in campaign.worlds.iter().enumerate() {
                for level in &world.levels {
                    let name = format!("{}-{}", w + 1, level.id);
                    assert!(checked.contains(&name.as_str()), "add {name} to `levels!`");
                }
            }
        }
    };
}

levels! {
    world_1_level_1: "1-1",
    world_1_level_2: "1-2",
    world_1_level_3: "1-3",
    world_1_star: "1-star",
    world_2_level_1: "2-1",
    world_2_level_2: "2-2",
    world_2_level_3: "2-3",
    world_2_star: "2-star",
    world_3_level_1: "3-1",
    world_3_level_2: "3-2",
    world_3_level_3: "3-3",
    world_3_star: "3-star",
}

/// Past the reach of its arena a boss never comes: floor there would be safe.
#[test]
fn every_arena_ends_at_a_wall_or_a_ledge() {
    for world in Campaign::shipped().worlds {
        for def in &world.levels {
            let level = &def.level;
            let Some(spawn) = level.boss_spawn() else {
                continue;
            };
            let (x0, x1) = Boss::spawn(spawn, level).arena();
            let y = spawn.cell.y;
            for x in [(x0 / TILE) as i32 - 1, (x1 / TILE) as i32] {
                let goes_on = level.supports(x, y + 1) && !level.is_solid(x, y);
                assert!(!goes_on, "{}: floor goes on at column {x}", def.key);
            }
        }
    }
}

/// Every level `--fate` changes.
fn optional() -> Vec<LevelDef> {
    let worlds = Campaign::shipped_with(true).worlds.into_iter();
    let levels = worlds.flat_map(|world| world.levels);
    levels
        .filter(|def| !def.level.zones().is_empty() || def.level.rules().adaptive)
        .collect()
}

#[test]
fn chance_never_closes_the_way_in_the_campaign() {
    for def in optional() {
        let ways = super::fate::every_way(&def.level);
        for (level, hero) in ways.iter().flat_map(|l| Character::ALL.map(|h| (l, h))) {
            let graph = explore(level, hero, level.player_start());
            let goal = level.goal_cell().unwrap();
            let mut targets = vec![goal];
            targets.extend(level.checkpoint_cells());
            targets.extend(level.secret_cell());
            for target in targets {
                assert!(
                    graph.reached.contains(&target),
                    "{} {hero:?} {target:?}",
                    def.key
                );
            }
            let to_goal = can_reach(&graph, goal);
            let stuck: Vec<_> = graph.reached.difference(&to_goal).collect();
            assert!(
                stuck.is_empty(),
                "{} {hero:?}: dead ends {stuck:?}",
                def.key
            );
        }
    }
}

#[test]
fn the_bot_finishes_the_campaign_with_its_options() {
    let levels = optional();
    assert_eq!(levels.len(), 5);
    std::thread::scope(|s| {
        for (def, hero) in levels.iter().flat_map(|d| Character::ALL.map(|h| (d, h))) {
            s.spawn(move || {
                let secret = def.level.secret_cell().map(|_| Exit::Secret);
                let exits = [Some(Exit::Goal), secret].into_iter().flatten();
                for (exit, seed) in exits.flat_map(|exit| [1, 2, 3].map(|seed| (exit, seed))) {
                    let world = World::enter(Arc::clone(&def.level), hero, Carry::default());
                    let mut world = world.with_seed(seed);
                    let mut bot = match exit {
                        Exit::Goal => Autopilot::default(),
                        Exit::Secret => Autopilot::for_secret(),
                    };
                    while world.status() == WorldStatus::Playing && world.time_left_secs() > 30 {
                        world.step(&bot.input(&world), &mut Vec::new());
                    }
                    let end = (world.exit(), world.lives());
                    // A king who learns may cost a life; no other level does.
                    let lives = world::START_LIVES - u32::from(def.level.boss_spawn().is_some());
                    let what = format!("{} {hero:?} {seed}: {end:?}", def.key);
                    assert!(end.0 == Some(exit) && end.1 >= lives, "{what}");
                }
            });
        }
    });
}

/// What a zone is without `--fate`: changing it changes the level everybody plays.
#[test]
fn without_its_options_each_zone_is_the_tile_the_level_was_made_with() {
    let plain = Campaign::shipped_with(false);
    for def in optional() {
        let mut levels = plain.worlds.iter().flat_map(|world| &world.levels);
        let level = &levels.find(|other| other.key == def.key).unwrap().level;
        let made_with = match def.key.as_str() {
            "3-glacier/2" => Tile::Air,
            _ => Tile::OneWay,
        };
        for cell in def.level.zones().iter().flat_map(|zone| zone.cells()) {
            let tile = level.tile(cell.x, cell.y);
            assert_eq!(tile, made_with, "{} {cell:?}", def.key);
        }
    }
}

#[test]
fn nobody_walks_into_a_hero_who_listens_to_dice() {
    for def in optional() {
        let Some(dice) = def.level.dice_cell() else {
            continue;
        };
        for at in def.level.bet_cells().iter().chain([&dice]) {
            let mut world = World::enter(Arc::clone(&def.level), Character::Nico, Carry::default());
            world.player = Player::spawn_as(Cell::new(at.x, dice.y).floor(), Character::Nico);
            let mut events = Vec::new();
            for _ in 0..30 * 120 {
                world.step(&Input::default(), &mut events);
            }
            assert!(!events.contains(&GameEvent::PlayerHurt), "{at:?}");
        }
    }
}

#[test]
fn nothing_is_left_to_chance_unless_asked() {
    for world in Campaign::shipped().worlds {
        for def in world.levels {
            let level = &def.level;
            assert!(
                level.zones().is_empty() && level.dice_cell().is_none(),
                "{}",
                def.key
            );
            assert!(
                level.bet_cells().is_empty() && !level.rules().adaptive,
                "{}",
                def.key
            );
            let bets = (0..level.height()).flat_map(|y| (0..level.width()).map(move |x| (x, y)));
            assert!(
                !bets.into_iter().any(|(x, y)| level.tile(x, y) == Tile::Bet),
                "{}",
                def.key
            );
        }
    }
}
