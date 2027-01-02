//! The campaign: walking the map, what opens when, and what is kept.

use super::*;

/// Two worlds: 1 then 2 (with a secret way to the star), and a second world
/// whose only level ends with a boss.
fn campaign() -> Arc<Campaign> {
    use crate::game::campaign::WorldFiles;
    const EASY: &str = "......\n......\nP.o.CG\n######";
    Arc::new(
        Campaign::from_files(&[
            WorldFiles {
                folder: "a",
                config: "name = \"A\"\ntheme = \"meadow\"\n[levels.1]\nname = \"One\"\n\
                         [levels.2]\nname = \"Two\"\n[levels.star]\nname = \"Star\"",
                map: "....*--+\n....:..|\n<-1-2..|\n....|..|\n....+-->",
                levels: &[
                    ("1", EASY),
                    ("2", "......\n......\nP.SCoG\n######"),
                    ("star", EASY),
                ],
            },
            WorldFiles {
                folder: "b",
                config: "name = \"B\"\ntheme = \"cave\"\n[levels.1]\nname = \"End\"",
                map: "<-1->",
                levels: &[("1", EASY)],
            },
        ])
        .unwrap(),
    )
}

fn game_with(progress: Progress) -> Game {
    let mut game = Game::campaign(campaign(), progress);
    game.step(&press_start());
    assert_eq!(game.screen(), Screen::Map);
    game.step(&Input::default());
    game
}

fn walk(game: &mut Game, input: Input) {
    game.step(&input);
    for _ in 0..400 {
        game.step(&Input::default());
    }
}

fn here(game: &Game) -> String {
    let p = game.journey().unwrap().progress();
    format!("{}/{}", p.world, p.place)
}

const LEFT: Input = Input {
    left: true,
    right: false,
    ..RIGHT
};
const UP: Input = Input {
    up: true,
    right: false,
    ..RIGHT
};
const BACK: Input = Input {
    back_pressed: true,
    right: false,
    ..RIGHT
};

/// Enters the level underfoot and runs right until it is over.
fn clear(game: &mut Game) {
    game.step(&press_start());
    assert_eq!(game.screen(), Screen::Playing);
    assert!(step_until(game, RIGHT, 900, |g| g.screen() == Screen::LevelComplete));
    game.step(&press_start());
    assert_eq!(game.screen(), Screen::Map);
    game.step(&Input::default());
}

#[test]
fn paths_open_as_levels_are_cleared() {
    let mut game = game_with(Progress::default());
    assert_eq!(here(&game), "a/start");
    walk(&mut game, RIGHT);
    assert_eq!(here(&game), "a/1");
    walk(&mut game, RIGHT);
    assert_eq!(here(&game), "a/1", "the way on is shut");
    game.drain_events();
    clear(&mut game);
    assert!(game.drain_events().contains(&GameEvent::PathOpened));
    let progress = game.journey().unwrap().progress().clone();
    assert!(progress.cleared.contains("a/1"));
    assert!(progress.score > 0 && progress.coins == 1);
    assert_eq!(progress.high_score, progress.score);
    walk(&mut game, RIGHT);
    assert_eq!(here(&game), "a/2");
    walk(&mut game, LEFT);
    assert_eq!(here(&game), "a/1", "and back");
}

#[test]
fn a_secret_exit_opens_only_the_secret_path() {
    let mut game = game_with(Progress {
        world: "a".into(),
        place: "2".into(),
        cleared: ["a/1".to_owned()].into(),
        ..Progress::default()
    });
    assert_eq!(here(&game), "a/2", "taken up where it was left");
    clear(&mut game);
    let outcome = game.journey().unwrap().outcome().unwrap();
    assert_eq!(outcome.exit, Exit::Secret);
    let down = Input {
        down: true,
        right: false,
        ..RIGHT
    };
    walk(&mut game, down);
    assert_eq!(here(&game), "a/2", "its goal was not reached");
    walk(&mut game, UP);
    assert_eq!(here(&game), "a/star");
    // The star: a life, once, and a short cut out of the world.
    let lives = game.journey().unwrap().progress().lives;
    clear(&mut game);
    assert_eq!(game.journey().unwrap().progress().lives, lives + 1);
    clear(&mut game);
    assert_eq!(game.journey().unwrap().progress().lives, lives + 1);
    walk(&mut game, RIGHT);
    assert_eq!(here(&game), "b/start", "on into the next world");
    walk(&mut game, press_start());
    assert_eq!(here(&game), "a/exit", "and back out of it");
}

#[test]
fn leaving_from_the_pause_keeps_lives_but_opens_nothing() {
    let mut game = game_with(Progress {
        world: "a".into(),
        place: "1".into(),
        lives: 2,
        ..Progress::default()
    });
    game.step(&press_start());
    game.step(&RIGHT);
    game.step(&press_pause());
    game.step(&BACK);
    assert_eq!(game.screen(), Screen::Map);
    assert!(game.world().is_none());
    let journey = game.journey().unwrap();
    assert_eq!(journey.progress().lives, 2);
    assert!(journey.progress().is_new() && journey.outcome().is_none());
    game.step(&BACK);
    assert_eq!(game.screen(), Screen::Title);
}

#[test]
fn a_game_over_costs_the_score_and_not_the_way_made() {
    let mut progress = Progress {
        lives: 1,
        score: 700,
        coins: 9,
        cleared: ["a/1".to_owned()].into(),
        ..Progress::default()
    };
    (progress.world, progress.place) = ("a".into(), "1".into());
    let mut game = game_with(progress);
    game.step(&press_start());
    // Nothing kills in this level but the clock.
    assert!(step_until(&mut game, Input::default(), 60_000, |g| {
        g.screen() == Screen::GameOver
    }));
    game.step(&press_start());
    assert_eq!(game.screen(), Screen::Map);
    let progress = game.journey().unwrap().progress();
    assert_eq!(progress.carry(), Carry::default());
    assert_eq!(progress.high_score, 700);
    assert!(progress.cleared.contains("a/1"));
}

#[test]
fn a_save_from_another_version_still_loads() {
    let mut game = game_with(Progress {
        world: "gone".into(),
        place: "7".into(),
        lives: 0,
        cleared: ["gone/7".to_owned()].into(),
        ..Progress::default()
    });
    assert_eq!(here(&game), "a/start");
    walk(&mut game, RIGHT);
    game.step(&press_start());
    assert_eq!(game.world().unwrap().lives(), 1, "never enters with none");
}

#[test]
fn a_save_never_strands_the_hero() {
    for (world, place, expected) in [
        ("gone", "1", "a/start"),
        ("gone", "exit", "a/start"),
        ("a", "exit", "a/start"),
        ("b", "1", "b/1"), // next to its start, whose path is always open
    ] {
        let game = game_with(Progress {
            world: world.into(),
            place: place.into(),
            ..Progress::default()
        });
        assert_eq!(here(&game), expected, "{world}/{place}");
    }
}

#[test]
fn leaving_a_level_no_path_leads_to_goes_back_where_the_hero_was() {
    let mut game = Game::campaign(Arc::new(Campaign::shipped()), Progress::default());
    game.set_character(Character::Lola);
    game.play_level(1, 2);
    game.step(&Input {
        pause_pressed: true,
        ..Input::default()
    });
    game.step(&Input {
        back_pressed: true,
        ..Input::default()
    });
    assert_eq!(game.screen(), Screen::Map);
    let progress = game.journey().unwrap().progress();
    assert_eq!((&*progress.world, &*progress.place), ("1-meadow", "start"));
    assert_eq!(progress.character, Character::Lola);
}

#[test]
fn both_heroes_are_picked_on_the_title_kept_and_played() {
    let campaign = Arc::new(Campaign::shipped());
    let mut game = Game::campaign(Arc::clone(&campaign), Progress::default());
    let down = Input {
        down: true,
        ..Input::default()
    };
    game.step(&down);
    assert_eq!(game.party(), Party::both(Character::Nico));
    game.step(&down);
    assert_eq!(
        game.party(),
        Party::both(Character::Nico),
        "held is one tap"
    );
    game.step(&Input::default());
    game.step(&Input {
        right: true,
        ..Input::default()
    });
    assert_eq!(game.party(), Party::both(Character::Lola));

    game.step(&press_start());
    let progress = game.journey().unwrap().progress().clone();
    assert_eq!(progress.party(), Party::both(Character::Lola));
    assert_eq!(Game::campaign(campaign, progress).party(), game.party());

    game.play_level(0, 0);
    let world = game.world().unwrap();
    assert_eq!(world.player().character(), Character::Lola);
    assert_eq!(world.partner().unwrap().character(), Character::Nico);
}

#[test]
fn a_full_score_stays_full() {
    let mut game = Game::campaign(
        Arc::new(Campaign::shipped()),
        Progress {
            score: u32::MAX,
            coins: u32::MAX,
            ..Progress::default()
        },
    );
    game.play_level(0, 0);
    let mut bot = crate::game::autopilot::Autopilot::default();
    while game.screen() == Screen::Playing {
        let input = bot.input(game.world().unwrap());
        game.step(&input);
    }
    let progress = game.journey().unwrap().progress();
    assert_eq!((progress.score, progress.coins), (u32::MAX, u32::MAX));
}

#[test]
fn any_level_can_be_started_directly() {
    let mut game = Game::campaign(campaign(), Progress::default());
    game.play_level(1, 0);
    assert_eq!(game.screen(), Screen::Playing);
    assert_eq!(game.journey().unwrap().level().name, "End");
    assert_eq!(here(&game), "b/1");
}

#[test]
fn the_last_boss_ends_the_story_once() {
    let campaign = Arc::new(Campaign::shipped());
    let world = campaign.worlds.len() - 1;
    let level = campaign.worlds[world]
        .levels
        .iter()
        .position(|l| l.level.boss_spawn().is_some())
        .unwrap();
    let mut finales = Vec::new();
    let mut progress = Progress::default();
    for _ in 0..2 {
        let mut game = Game::campaign(Arc::clone(&campaign), progress);
        game.play_level(world, level);
        let mut bot = crate::game::autopilot::Autopilot::default();
        while game.screen() == Screen::Playing {
            let input = bot.input(game.world().unwrap());
            game.step(&input);
        }
        let journey = game.journey().unwrap();
        finales.push(journey.outcome().unwrap().finale);
        progress = journey.progress().clone();
    }
    assert_eq!(finales, [true, false]);
}

#[test]
fn down_goes_round_the_ways_to_play_and_up_goes_back() {
    let mut game = Game::campaign(Arc::new(Campaign::shipped()), Progress::default());
    let (up, down) = (
        Input {
            up: true,
            ..Input::default()
        },
        Input {
            down: true,
            ..Input::default()
        },
    );
    let lead = Character::Nico;
    let ways = [
        (down, Party::both(lead)),
        (down, Party::two_players(lead)),
        (down, Party::alone(lead)),
        (up, Party::two_players(lead)),
        (up, Party::both(lead)),
        (up, Party::alone(lead)),
    ];
    for (key, party) in ways {
        game.step(&key);
        game.step(&Input::default());
        assert_eq!(game.party(), party);
    }
}

#[test]
fn the_save_keeps_who_plays() {
    let campaign = Arc::new(Campaign::shipped());
    let mut game = Game::campaign(Arc::clone(&campaign), Progress::default());
    let party = Party::two_players(Character::Lola);
    game.set_party(party);
    game.step(&Input {
        start_pressed: true,
        ..Input::default()
    });
    let saved = game.journey().unwrap().progress().clone();
    assert_eq!(Game::campaign(campaign, saved).party(), party);
}
