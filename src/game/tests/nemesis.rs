//! The nemesis: the gate of phase 6 (`openspec`: nemesis, saves).

use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::boss::BOSS_HP;
use crate::game::enemy::EnemyKind;
use crate::game::habits::{Habits, Tally};
use crate::game::journey::Archive;
use crate::game::nemesis::{Fall, Foe, Nemesis, Trait, FALLS_NEEDED, HISTORY};
use crate::game::run::{Kind, Plan, Rooms, Run};

/// Ten seconds and a hundred attacks of a boss, met `air` percent of the time in the air and
/// `dash` times with the dash spent.
fn fall(to: Foe, air: u32, dash: u32) -> Fall {
    Fall {
        to,
        room: "The Attic".into(),
        seen: 1200,
        air: air * 12,
        ready: 100,
        dash,
    }
}

const KINDS: [BossKind; 3] = [BossKind::Beetle, BossKind::Bat, BossKind::Hedgehog];

/// Every nemesis the rules allow that differs in what it does, and falls it is made of.
fn all() -> Vec<(BossKind, Vec<Fall>)> {
    let foes = [Foe::Beetle, Foe::Jelly, Foe::Bat, Foe::Hedgehog, Foe::Pit];
    let habits = [90, 10, 50]
        .into_iter()
        .flat_map(|air| [(air, 90), (air, 10)]);
    let mut all: Vec<(Nemesis, Vec<Fall>)> = Vec::new();
    for (to, (air, dash)) in foes
        .iter()
        .flat_map(|to| habits.clone().map(move |h| (*to, h)))
    {
        let falls = vec![fall(to, air, dash); FALLS_NEEDED];
        for nemesis in KINDS.map(|kind| Nemesis::of(kind, &falls).unwrap()) {
            if !all.iter().any(|(other, _)| {
                other.traits() == nemesis.traits() && other.kind() == nemesis.kind()
            }) {
                all.push((nemesis, falls.clone()));
            }
        }
    }
    all.into_iter()
        .map(|(nemesis, falls)| (nemesis.kind(), falls))
        .collect()
}

#[test]
fn each_trait_comes_from_the_falls() {
    let falls = [
        fall(Foe::Jelly, 80, 10),
        fall(Foe::Spikes, 70, 90),
        fall(Foe::Jelly, 60, 95),
        fall(Foe::Bat, 90, 85),
    ];
    assert!(
        Nemesis::of(BossKind::Beetle, &falls[..2]).is_none(),
        "too few"
    );
    let king = Nemesis::of(BossKind::Beetle, &falls).unwrap();
    let jellies = Trait::Guarded {
        by: EnemyKind::Hopper,
        times: 2,
    };
    let patient = Trait::Patient { dash: 70 };
    assert_eq!(king.traits(), [Trait::Sly { air: 75 }, patient, jellies]);
    assert_eq!(king.name(), "Grudge the sly");
    let lines = king.lines();
    assert_eq!(lines[0], "Last time: a bat, in The Attic.");
    for (line, said) in lines[1..].iter().zip(["75%", "70%", "a jelly 2 times"]) {
        assert!(line.contains(said), "{line}");
    }
    // Only the beetle king feints: others say nothing of jumps.
    let queen = Nemesis::of(BossKind::Bat, &falls).unwrap();
    assert_eq!(queen.traits(), [patient, jellies]);
    assert_eq!(queen.name(), "Vesper the patient");

    let calm = Nemesis::of(BossKind::Beetle, &vec![fall(Foe::Pit, 40, 40); 5]).unwrap();
    assert_eq!(calm.traits(), []);
    assert_eq!(calm.lines().len(), 1);
    assert_eq!(calm.name(), "Grudge who remembers");
}

#[test]
fn a_trait_takes_enough_to_tell() {
    let traits = |change: fn(&mut Fall)| {
        let mut falls = vec![fall(Foe::Pit, 90, 90); 3];
        falls.iter_mut().for_each(change);
        let nemesis = Nemesis::of(BossKind::Beetle, &falls).unwrap();
        nemesis.traits().to_vec()
    };
    let (sly, patient) = (Trait::Sly { air: 100 }, Trait::Patient { dash: 100 });
    assert_eq!(traits(|f| (f.seen, f.air, f.dash) = (79, 79, 0)), []);
    assert_eq!(traits(|f| (f.seen, f.air, f.dash) = (80, 80, 0)), [sly]);
    assert_eq!(traits(|f| (f.air, f.ready, f.dash) = (600, 1, 1)), []);
    assert_eq!(
        traits(|f| (f.air, f.ready, f.dash) = (600, 2, 2)),
        [patient]
    );
    // One fall to a monster is no reason to bring it.
    let falls = [Foe::Bat, Foe::Jelly, Foe::Beetle].map(|to| fall(to, 50, 50));
    let nemesis = Nemesis::of(BossKind::Beetle, &falls).unwrap();
    assert_eq!(nemesis.guard(), None);
    // Of two that won as often, the latest.
    let falls = [Foe::Bat, Foe::Jelly, Foe::Jelly, Foe::Bat].map(|to| fall(to, 50, 50));
    let nemesis = Nemesis::of(BossKind::Beetle, &falls).unwrap();
    assert_eq!(nemesis.guard(), Some(EnemyKind::Bat));
}

fn press_start() -> Input {
    Input {
        start_pressed: true,
        ..Input::default()
    }
}

fn campaign(progress: Progress) -> Game {
    Game::campaign(Arc::new(Campaign::shipped()), progress)
}

fn archive(game: &Game) -> &Archive {
    &game.journey().unwrap().progress().archive
}

/// Loses one life to the clock.
fn lose_a_life(game: &mut Game) {
    let before = archive(game).falls.len();
    game.world.as_mut().unwrap().time_left_ticks = 1;
    game.step(&Input::default());
    assert!(archive(game).falls.len() > before || before == HISTORY);
    while game.world().is_some_and(|world| world.player().is_dead())
        && game.screen() == Screen::Playing
    {
        game.step(&Input::default());
    }
}

#[test]
fn lives_lost_in_runs_are_remembered_and_not_for_ever() {
    let mut game = campaign(Progress::default());
    game.start_own_run(1);
    lose_a_life(&mut game);
    let first = &archive(&game).falls[0];
    assert_eq!(
        (first.to, first.room.as_str()),
        (Foe::Time, "The Threshold")
    );
    assert_eq!((first.seen, first.air), (0, 0), "nobody was there to see");
    for _ in 0..HISTORY + 5 {
        lose_a_life(&mut game);
        if game.screen() == Screen::GameOver {
            game.step(&press_start());
        }
    }
    assert_eq!(archive(&game).falls.len(), HISTORY);

    // The campaign leaves none.
    let mut game = campaign(Progress::default());
    game.play_level(0, 0);
    game.world.as_mut().unwrap().time_left_ticks = 1;
    game.step(&Input::default());
    assert!(game.world().unwrap().player().is_dead());
    assert_eq!(archive(&game).falls.len(), 0);
}

/// To the boss room of the run under way, by the first exit of each room.
fn to_the_boss(game: &mut Game) {
    while game.run().unwrap().node().room.kind != Kind::Boss {
        leave_the_room(game);
    }
}

fn leave_the_room(game: &mut Game) {
    let world = game.world.as_mut().unwrap();
    (world.exit, world.status) = (Some(Exit::Goal), WorldStatus::Complete);
    game.step(&Input::default());
}

/// A run of one's own, at the door of a boss room, before it is entered.
fn at_the_door(seed: u64, hero: Character) -> Run {
    let plan = Plan::draw(&Rooms::shipped(), seed, Party::alone(hero));
    let mut run = Run::new(plan, true);
    while run.node().room.kind != Kind::Boss {
        let mut world = run.enter();
        world.habits.near = 0.25;
        world.exit = Some(Exit::Goal);
        assert!(run.leave(&world));
    }
    run
}

/// The same, where the boss is of this `kind`.
fn at_the_door_of(kind: BossKind, from: u64, hero: Character) -> Run {
    let mut runs = (from..).map(|seed| at_the_door(seed, hero));
    let of = |run: &Run| run.node().level.boss_spawn().unwrap().kind;
    runs.find(|run| of(run) == kind).unwrap()
}

#[test]
fn what_took_a_life_is_what_is_remembered() {
    let map = "P....\n.w.^.\n#####";
    let foe = |x: f32, hearts| {
        let mut world = World::new(Level::parse(map).unwrap());
        world.hearts = hearts;
        world.player = Player::spawn_as(Vec2::new(x * TILE, 2.0 * TILE), Character::Nico);
        world.step(&Input::default(), &mut Vec::new());
        world.fell_to()
    };
    assert_eq!(foe(1.5, 1), Some(Foe::Beetle));
    assert_eq!(foe(3.5, 1), Some(Foe::Spikes));
    assert_eq!(foe(1.5, 2), None, "a heart is no life");
    let mut world = World::new(Level::parse("P....\n#....").unwrap());
    world.player = Player::spawn_as(Vec2::new(3.5 * TILE, 30.0 * TILE), Character::Nico);
    world.step(&Input::default(), &mut Vec::new());
    assert_eq!(world.fell_to(), Some(Foe::Pit));
    for (kind, foe) in KINDS
        .into_iter()
        .zip([Foe::BeetleKing, Foe::BatQueen, Foe::SpineKing])
    {
        let mut world = at_the_door_of(kind, 0, Character::Nico).enter();
        world.player = Player::spawn_as(Vec2::new(20.0 * TILE, 13.0 * TILE), Character::Nico);
        while world.fell_to().is_none() {
            world.step(&Input::default(), &mut Vec::new());
        }
        assert_eq!(world.fell_to(), Some(foe));
    }
}

#[test]
fn a_nemesis_waits_at_the_end_of_your_own_runs_only() {
    let mut progress = Progress::default();
    progress.archive.falls = vec![fall(Foe::Jelly, 20, 90); 4];
    let mut game = campaign(progress.clone());
    game.start_run(5);
    to_the_boss(&mut game);
    assert!(game.run().unwrap().nemesis().is_none(), "a shared run");
    assert!(game.world().unwrap().enemies().is_empty());
    for _ in 0..3 {
        lose_a_life(&mut game);
    }
    assert_eq!(game.screen(), Screen::GameOver);
    game.step(&press_start());
    to_the_boss(&mut game);
    assert!(game.run().unwrap().nemesis().is_none(), "played again");

    let mut game = campaign(progress);
    game.start_own_run(5);
    assert!(game.run().unwrap().nemesis().is_none(), "not in this room");
    to_the_boss(&mut game);
    assert!(game.run().unwrap().nemesis().is_some());
    let world = game.world().unwrap();
    assert_eq!(world.boss().unwrap().hp(), BOSS_HP);
    assert_eq!(world.enemies()[0].kind(), EnemyKind::Hopper);
    assert!(world.habits().dash > 0.8);
    assert!(world.level().rules().adaptive, "it can use what it expects");

    // What it expects is not what you did.
    lose_a_life(&mut game);
    let last = archive(&game).falls.last().unwrap();
    assert_eq!((last.seen, last.ready), (0, 0));
    assert_eq!(archive(&game).settled, 0);
    assert!(game.run().unwrap().nemesis().is_some(), "it is still there");

    // Beaten, it forgets.
    let mut bot = Autopilot::default();
    while game.run().unwrap().nemesis().is_some() {
        let world = game.world().unwrap();
        assert!(world.time_left_secs() > 100);
        let input = bot.input(world);
        game.step(&input);
    }
    assert_eq!(archive(&game).settled, 1);
    assert!(archive(&game).falls.is_empty());
}

#[test]
fn a_nemesis_beaten_and_left_by_the_menu_forgets_too() {
    for beaten in [false, true] {
        let mut progress = Progress::default();
        progress.archive.falls = vec![fall(Foe::Pit, 50, 50); 4];
        let mut game = campaign(progress);
        game.start_own_run(5);
        to_the_boss(&mut game);
        let mut bot = Autopilot::default();
        while beaten && game.world().unwrap().boss().is_some() {
            let input = bot.input(game.world().unwrap());
            game.step(&input);
        }
        game.give_up();
        let kept = archive(&game);
        let expected = if beaten { (1, 0) } else { (0, 4) };
        assert_eq!((kept.settled, kept.falls.len()), expected);
    }
}

#[test]
fn a_nemesis_is_made_of_the_falls_up_to_its_door() {
    let mut game = campaign(Progress::default());
    game.start_own_run(5);
    for _ in 0..3 {
        lose_a_life(&mut game);
    }
    assert_eq!(game.screen(), Screen::GameOver);
    // The same run again: three falls make a nemesis by now.
    game.step(&press_start());
    to_the_boss(&mut game);
    let nemesis = game.run().unwrap().nemesis().expect("three falls");
    assert_eq!(nemesis.lines(), ["Last time: the clock, in The Threshold."]);

    // Lost against it: no grudge is settled.
    for _ in 0..3 {
        lose_a_life(&mut game);
    }
    assert_eq!(game.screen(), Screen::GameOver);
    assert_eq!((archive(&game).settled, archive(&game).falls.len()), (0, 6));
}

#[test]
fn a_nemesis_is_announced_as_its_room_is_entered() {
    for falls in [vec![], vec![fall(Foe::Pit, 50, 50); FALLS_NEEDED]] {
        let mut progress = Progress::default();
        progress.archive.falls = falls.clone();
        let mut game = campaign(progress);
        game.start_own_run(5);
        let mut met = 0;
        while game.run().unwrap().node().room.kind != Kind::Boss {
            assert_eq!(met, 0);
            let world = game.world.as_mut().unwrap();
            world.exit = Some(Exit::Goal);
            game.next_room();
            let events = game.drain_events();
            met += events
                .iter()
                .filter(|e| **e == GameEvent::NemesisMet)
                .count();
        }
        assert_eq!(met, usize::from(!falls.is_empty()));
    }
}

#[test]
fn a_nemesis_expects_what_its_traits_say_and_teaches_the_run_nothing() {
    let expects = |air, dash| {
        let falls = vec![fall(Foe::Pit, air, dash); FALLS_NEEDED];
        let habits = Nemesis::of(BossKind::Beetle, &falls)
            .unwrap()
            .expects(Habits::UNKNOWN);
        (habits.air, habits.dash, habits.near)
    };
    assert_eq!(expects(90, 90), (0.9, 0.9, 0.5));
    assert_eq!(expects(10, 10), (0.1, 0.5, 0.5));
    assert_eq!(expects(60, 60), (0.9, 0.9, 0.5), "just often enough");
    assert_eq!(expects(59, 59), (0.5, 0.5, 0.5));
    assert_eq!(expects(25, 0), (0.1, 0.5, 0.5));
    assert_eq!(expects(26, 0), (0.5, 0.5, 0.5));

    let mut run = at_the_door(5, Character::Nico);
    run.expect(&vec![fall(Foe::Pit, 90, 90); FALLS_NEEDED]);
    let mut world = run.enter();
    let habits = world.habits();
    assert_eq!(
        (habits.dash, habits.near),
        (0.9, 0.25),
        "and what the run saw"
    );
    world.exit = Some(Exit::Goal);
    assert!(run.leave(&world));
    run.expect(&[]);
    let before = Habits {
        near: 0.25,
        ..Habits::UNKNOWN
    };
    assert_eq!(run.enter().habits(), &before);
}

#[test]
fn a_guard_does_not_make_it_forget_before_the_fight() {
    for kind in KINDS {
        let mut run = at_the_door_of(kind, 0, Character::Nico);
        run.expect(&vec![fall(Foe::Jelly, 90, 90); FALLS_NEEDED]);
        let mut world = run.enter();
        let expected = world.habits().air;
        assert_eq!(world.enemies()[0].kind(), EnemyKind::Hopper);
        let (left, _) = world.boss().unwrap().arena();
        // At the edge of the arena: the boss sleeps, and his guard is too far to hop.
        world.player = Player::spawn_as(Vec2::new(left - 1.5 * TILE, 13.0 * TILE), Character::Nico);
        for _ in 0..120 * 10 {
            world.player.invuln = 2;
            world.step(&Input::default(), &mut Vec::new());
        }
        assert!(!world.boss().unwrap().is_fighting());
        assert_eq!((world.habits().air, world.habits().dash), (expected, 0.9));
    }
}

#[test]
fn a_fall_counts_the_steps_under_attack() {
    let level = Level::parse("P........\n.....h...\n#########").unwrap();
    let rules = Rules {
        adaptive: true,
        ..level.rules()
    };
    let level = Arc::new(level.with_rules(rules));
    let mut world = World::enter(level, Character::Nico, Carry::default());
    world.player = Player::spawn_as(Vec2::new(1.5 * TILE, 2.0 * TILE), Character::Nico);
    let mut hops = 0;
    for _ in 0..600 {
        world.player.invuln = 2;
        world.step(&Input::default(), &mut Vec::new());
        hops += u32::from(world.enemies()[0].is_landing());
    }
    let life = world.life();
    assert!(hops > 60);
    assert_eq!((life.seen, life.air, life.ready), (hops, 0, 0));
    world.time_left_ticks = 1;
    while world.lives() == world::START_LIVES || world.player().is_dead() {
        world.step(&Input::default(), &mut Vec::new());
    }
    assert_eq!(world.life().seen, 0, "another life");
}

/// Of a life against a boss, how many attacks he was ready for and how many met a spent dash,
/// if Lola dashes `early`, before he looks ready, or only once he rushes.
fn dashes(early: bool) -> (u32, u32) {
    let run = at_the_door_of(BossKind::Beetle, 0, Character::Lola);
    let mut world = run.enter();
    world.player = Player::spawn_as(Vec2::new(22.0 * TILE, 13.0 * TILE), Character::Lola);
    let mut was = BossState::Asleep;
    for _ in 0..120 * 60 {
        let now = world.boss().unwrap().state();
        let dash = match now {
            BossState::WindingUp { ticks } => early && ticks == 20,
            BossState::Attacking { .. } => !early && !matches!(was, BossState::Attacking { .. }),
            _ => false,
        };
        was = now;
        let input = Input {
            dash_pressed: dash,
            ..Input::default()
        };
        world.player.invuln = 2;
        world.step(&input, &mut Vec::new());
    }
    (world.life().ready, world.life().dash)
}

#[test]
fn a_dash_that_answers_an_attack_is_not_one_spent_before_it() {
    let (ready, dash) = dashes(false);
    assert!(ready > 8 && dash * 10 < ready, "{dash} of {ready}");
    let (ready, dash) = dashes(true);
    assert!(ready > 8 && dash * 10 > ready * 8, "{dash} of {ready}");
}

#[test]
fn the_bot_beats_every_nemesis_in_every_boss_room() {
    let fights: Vec<_> = all()
        .into_iter()
        .flat_map(|(kind, falls)| Character::ALL.map(|hero| (kind, falls.clone(), hero)))
        .collect();
    assert_eq!(fights.len(), (5 * 3 * 2 + 5 * 2 + 5 * 2) * 2);
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((kind, falls, hero)) = fights.get(i) else {
                    return;
                };
                let mut run = at_the_door_of(*kind, i as u64 * 1000, *hero);
                run.expect(falls);
                let (mut world, mut bot) = (run.enter(), Autopilot::default());
                while world.status() == WorldStatus::Playing && world.time_left_secs() > 150 {
                    world.step(&bot.input(&world), &mut Vec::new());
                }
                let who = format!("{hero:?} {:?}", run.nemesis().unwrap());
                assert_eq!(world.exit(), Some(Exit::Goal), "{who}");
                assert_eq!(world.lives(), world::START_LIVES, "{who}");
            });
        }
    });
}

#[test]
fn falls_in_a_save_are_bounded_and_one_that_makes_no_sense_costs_nothing_else() {
    let mut long = Progress::default();
    long.archive.falls = (0..50).map(|i| fall(Foe::Bat, i, 0)).collect();
    let long: Progress = toml::from_str(&toml::to_string(&long).unwrap()).unwrap();
    let falls = long.archive.falls;
    assert_eq!((falls.len(), falls[0].air), (HISTORY, 30 * 12), "the last");

    let good = "to = \"bat\"\nroom = \"The Attic\"\nseen = 1\nair = 1\nready = 0\ndash = 0\n";
    let bad = [
        good.replace("bat", "dragon"),
        good.replace("seen = 1", "seen = -1"),
        good.replace("room = ", "where = "),
        good.replace("The Attic", &"Long ".repeat(99)),
        good.replace("The Attic", ""),
        good.replace("The Attic", "Two\\nlines"),
        good.replace("air = 1", "air = 2"),
        good.replace("dash = 0", "dash = 1"),
    ];
    let falls: String = bad
        .iter()
        .map(|fall| format!("[[archive.falls]]\n{fall}"))
        .collect();
    let save = format!("lives = 42\ncleared = [\"1-meadow/1\"]\n{falls}[[archive.falls]]\n{good}");
    let progress: Progress = toml::from_str(&save).unwrap();
    assert_eq!((progress.lives, progress.cleared.len()), (42, 1));
    assert_eq!(progress.archive.falls.len(), 1);
    for nonsense in ["falls = 3", "[archive.falls]\nto = 1"] {
        let save = format!("lives = 42\n[archive]\nplayed = 2\n{nonsense}\n");
        let progress: Progress = toml::from_str(&save).unwrap();
        assert_eq!((progress.lives, progress.archive.played), (42, 2));
        assert_eq!(progress.archive.falls, []);
    }
    let rooms = Rooms::shipped();
    let names = rooms.iter().map(|room| room.name.len());
    assert!(names.max().unwrap() <= crate::game::nemesis::ROOM_NAME);
}

#[test]
fn a_life_is_told_by_what_heroes_do_and_not_by_what_is_done_to_them() {
    // Two players: of two heroes, one has a dash.
    let run = at_the_door_of(BossKind::Beetle, 0, Character::Nico);
    let level = Arc::clone(&run.node().level);
    let mut world = World::enter(level, Party::two_players(Character::Nico), Carry::default());
    let at = |x: f32, hero| Player::spawn_as(Vec2::new(x * TILE, 13.0 * TILE), hero);
    world.player = at(14.0, Character::Nico);
    world.partner.as_mut().unwrap().hero = at(22.0, Character::Lola);
    let (mut looked, mut attacked) = (0, 0);
    for _ in 0..120 * 30 {
        world.player.invuln = 2;
        world.partner.as_mut().unwrap().hero.invuln = 2;
        world.step(&Input::default(), &mut Vec::new());
        let boss = world.boss().unwrap();
        looked += u32::from(boss.is_ready());
        attacked += u32::from(matches!(boss.state(), BossState::Attacking { .. }));
    }
    assert!(looked > 3);
    assert_eq!(world.life().ready, looked);
    assert!(world.life().seen > attacked, "both are seen");

    // Thrown back by a hit, a hero who never jumps is in the air, but not for long.
    let mut world = at_the_door_of(BossKind::Beetle, 0, Character::Nico).enter();
    world.player = at(20.0, Character::Nico);
    let mut thrown = 0;
    for _ in 0..120 * 60 {
        world.hearts = 2;
        let before = world.life();
        world.step(&Input::default(), &mut Vec::new());
        if world.player().is_stunned() {
            assert_eq!(world.life(), before);
            thrown += 1;
        }
    }
    let Tally { seen, air, .. } = world.life();
    assert!(thrown > 0 && seen > 240);
    assert!(air * 4 <= seen, "{air} of {seen}, {thrown}");
}
