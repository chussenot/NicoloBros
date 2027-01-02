//! Game-level tests: the screen state machine, the shipped level's map, and
//! proof that the level can be finished (statically, and by playing it).

mod adaptive;
mod autopilot;
mod characters;
mod dash;
mod determinism;
mod dice;
mod familiar;
mod fate;
mod gates;
mod journey;
mod labs;
mod momentum;
mod nemesis;
mod party;
mod platforms;
mod reach;
mod replay;
mod run;
mod slam;
mod springs;
mod techniques;
mod tempers;
mod two_players;
mod worlds;

use super::*;

fn press_start() -> Input {
    Input {
        start_pressed: true,
        ..Input::default()
    }
}

fn press_pause() -> Input {
    Input {
        pause_pressed: true,
        ..Input::default()
    }
}

const RIGHT: Input = Input {
    dash_pressed: false,
    slam_pressed: false,
    familiar_pressed: false,
    switch_pressed: false,
    wait_pressed: false,
    shake_pressed: false,
    left: false,
    right: true,
    jump: false,
    jump_pressed: false,
    run: false,
    start_pressed: false,
    pause_pressed: false,
    up: false,
    down: false,
    back_pressed: false,
    second: Pad::NONE,
};

/// A coin, a walker, then a pit right after the start.
const DOOM: &str = "\
.................
.................
P.o.......w......
#####...#########";

/// Steps until `cond` holds, at most `limit` steps. Returns whether it did.
fn step_until(game: &mut Game, input: Input, limit: usize, cond: impl Fn(&Game) -> bool) -> bool {
    for _ in 0..limit {
        game.step(&input);
        if cond(game) {
            return true;
        }
    }
    false
}

#[test]
fn title_starts_a_fresh_world_and_pause_toggles() {
    let mut game = Game::new();
    assert_eq!(game.screen(), Screen::Title);
    assert!(game.world().is_none());
    game.step(&Input::default());
    assert_eq!(game.screen(), Screen::Title, "nothing without start");
    game.step(&press_start());
    assert_eq!(game.screen(), Screen::Playing);
    let world = game.world().expect("a world in play");
    assert_eq!(world.lives(), world::START_LIVES);
    assert_eq!(world.score(), 0);

    game.step(&RIGHT);
    let tick = game.world().unwrap().tick();
    game.step(&press_pause());
    assert_eq!(game.screen(), Screen::Paused);
    let frozen = game.world().unwrap().clone();
    for _ in 0..120 {
        game.step(&RIGHT);
    }
    assert_eq!(game.world().unwrap(), &frozen, "nothing moves while paused");
    assert_eq!(game.world().unwrap().tick(), tick);
    game.step(&press_pause());
    assert_eq!(game.screen(), Screen::Playing);
    game.step(&press_pause());
    game.step(&press_start());
    assert_eq!(game.screen(), Screen::Playing, "start also resumes");
    game.step(&RIGHT);
    assert_eq!(game.world().unwrap().tick(), tick + 1);
    assert!(
        game.ticks() > game.world().unwrap().tick(),
        "game ticks count every screen"
    );
}

#[test]
fn game_over_after_the_last_life_and_start_returns_to_title_with_a_full_reset() {
    let mut game = Game::with_level(Level::parse(DOOM).unwrap());
    game.step(&press_start());
    // Walk into the pit, life after life.
    let over = step_until(&mut game, RIGHT, 5000, |g| g.screen() != Screen::Playing);
    assert!(over);
    assert_eq!(game.screen(), Screen::GameOver);
    let events = game.drain_events();
    let count = |want: GameEvent| events.iter().filter(|e| **e == want).count();
    assert_eq!(count(GameEvent::PlayerDied), world::START_LIVES as usize);
    assert_eq!(count(GameEvent::GameOver), 1);
    assert_eq!(*events.last().unwrap(), GameEvent::GameOver);
    let world = game.world().expect("the final world stays readable");
    assert_eq!(world.lives(), 0);
    assert_eq!(world.coin_count(), 1, "coins stay collected across deaths");
    assert_eq!(world.score(), world::COIN_SCORE);
    assert_eq!(game.high_score(), world::COIN_SCORE);

    // Further steps on the game-over screen change nothing...
    for _ in 0..60 {
        game.step(&RIGHT);
    }
    assert_eq!(game.screen(), Screen::GameOver);
    assert!(game.drain_events().is_empty());
    // ...until start: back to the title, then a completely fresh run.
    game.step(&press_start());
    assert_eq!(game.screen(), Screen::Title);
    assert!(game.world().is_none());
    game.step(&press_start());
    assert_eq!(game.screen(), Screen::Playing);
    let world = game.world().unwrap();
    assert_eq!(world.lives(), world::START_LIVES);
    assert_eq!(world.hearts(), world::MAX_HEARTS);
    assert_eq!(world.score(), 0);
    assert_eq!(world.coin_count(), 0);
    assert!(world.coins().iter().all(|c| !c.collected()));
    assert_eq!(world.enemies().len(), 1);
    assert_eq!(world.enemies()[0].state(), EnemyState::Dormant);
    assert_eq!(world.tick(), 0);
    assert_eq!(world.time_left_secs(), world::TIME_LIMIT_SECS);
    assert_eq!(
        game.high_score(),
        world::COIN_SCORE,
        "the high score survives"
    );
}

#[test]
fn level_complete_then_start_returns_to_title() {
    let mut game = Game::with_level(
        Level::parse(
            "\
..........
..........
..........
..........
P.o...C.G.
##########",
        )
        .unwrap(),
    );
    game.step(&press_start());
    assert!(step_until(&mut game, RIGHT, 600, |g| g.screen() != Screen::Playing));
    assert_eq!(game.screen(), Screen::LevelComplete);
    let events = game.drain_events();
    assert_eq!(
        events
            .iter()
            .filter(|e| **e == GameEvent::LevelComplete)
            .count(),
        1
    );
    let world = game.world().unwrap();
    assert_eq!(world.status(), WorldStatus::Complete);
    assert_eq!(world.score(), world::COIN_SCORE + world.time_bonus());
    assert_eq!(game.high_score(), world.score());
    game.step(&press_pause());
    assert_eq!(
        game.screen(),
        Screen::LevelComplete,
        "pause does nothing here"
    );
    game.step(&press_start());
    assert_eq!(game.screen(), Screen::Title);
}

#[test]
fn events_are_drained_exactly_once() {
    let mut game = Game::with_level(Level::parse(DOOM).unwrap());
    game.step(&press_start());
    game.step(&Input {
        jump: true,
        jump_pressed: true,
        ..Input::default()
    });
    assert_eq!(game.drain_events(), vec![GameEvent::Jumped]);
    assert!(game.drain_events().is_empty());
}

#[test]
fn level1_map_is_valid() {
    let level = Level::parse(level::LEVEL1).expect("level1.txt parses");
    // Rectangular, one start and at most one goal: parse checks those.
    // validate: a goal, a checkpoint, and ground under every spawn.
    level.validate().expect("level1.txt is playable");
    assert!(
        (180..=240).contains(&level.width()),
        "width {}",
        level.width()
    );
    assert!(
        (18..=20).contains(&level.height()),
        "height {}",
        level.height()
    );
    let count = |ch: char| level::LEVEL1.chars().filter(|c| *c == ch).count();
    assert_eq!(count('P'), 1);
    assert_eq!(count('G'), 1);
    assert!(count('C') >= 1);
    assert!(
        count('w') >= 3 && count('h') >= 2,
        "both enemy kinds appear"
    );
    assert!(count('o') >= 30, "plenty of coins");
    assert!(count('=') > 0 && count('^') > 0 && count('B') > 0);
    // The checkpoint is around the middle; the goal near the end.
    let cp = level.checkpoint_cells()[0];
    assert!(cp.x > level.width() / 3 && cp.x < level.width() * 2 / 3);
    assert!(level.goal_cell().unwrap().x > level.width() * 9 / 10);
    // Every row of the source has the same width (no trailing spaces).
    let widths: Vec<usize> = level::LEVEL1.lines().map(|l| l.len()).collect();
    assert!(widths.iter().all(|w| *w == level.width() as usize));
}
