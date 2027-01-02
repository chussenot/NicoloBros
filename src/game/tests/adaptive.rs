//! Opponents that learn: the gate of phase 4 (`openspec`: habits, adaptive-opponents).

use super::*;
use crate::game::boss::BossState;
use crate::game::enemy::{EnemyState, HOPPER_CROUCH_TICKS};
use crate::game::habits::{hops, Habits, Hop};

fn king(hero: Character, seed: u64) -> World {
    let level = Arc::new(lab::find("king").unwrap());
    World::enter(level, hero, Carry::default()).with_seed(seed)
}

/// Where the attack this hero reacts to is: the king, or a jelly, on the way.
fn attacked(world: &World) -> bool {
    let rush = world
        .boss()
        .is_some_and(|b| matches!(b.state(), BossState::Attacking { .. }));
    let hops = |e: &Enemy| e.state() == EnemyState::Hopping;
    rush || world.enemies().iter().any(hops)
}

/// Jumps once at each attack.
fn jumper(world: &World) -> Input {
    let player = world.player();
    Input {
        jump: attacked(world) || !player.on_ground(),
        jump_pressed: attacked(world) && player.on_ground(),
        ..Input::default()
    }
}

/// In the arena of the king lab, where nothing can hurt.
fn in_arena(hero: Character, seed: u64) -> World {
    let mut world = king(hero, seed);
    world.player = Player::spawn_as(Cell::new(22, 10).floor(), hero);
    world
}

fn step(world: &mut World, input: &Input) {
    // Hurting would end the experiment, not change it.
    world.player.invuln = 2;
    world.step(input, &mut Vec::new());
}

fn share<T: PartialEq>(all: &[T], one: T) -> f32 {
    all.iter().filter(|x| **x == one).count() as f32 / all.len() as f32
}

/// A level that learns, from its map.
fn learns(map: &str) -> Arc<Level> {
    let level = Level::parse(map).unwrap();
    let rules = level::Rules {
        adaptive: true,
        ..level.rules()
    };
    Arc::new(level.with_rules(rules))
}

/// The first hops of an eager jelly and a wary one at a party with these `habits`, and how
/// fast each left the ground.
fn hops_with(habits: Habits) -> Vec<(Hop, Vec2)> {
    let level = learns("P.....................\n......................\n....h.........h.......\n######################");
    let mut hops = Vec::new();
    for seed in 0..200 {
        let mut world =
            World::enter(Arc::clone(&level), Character::Nico, Carry::default()).with_seed(seed);
        world.habits = habits;
        world.player = Player::spawn_as(Vec2::new(9.0 * TILE, 3.0 * TILE), Character::Nico);
        let mut hopped = [false; 2];
        for _ in 0..200 {
            step(&mut world, &Input::default());
            for (jelly, hopped) in world.enemies().iter().zip(&mut hopped) {
                if jelly.state() == EnemyState::Hopping && !*hopped {
                    *hopped = true;
                    hops.push((jelly.hop, jelly.vel));
                }
            }
        }
        assert_eq!(hopped, [true; 2]);
    }
    hops
}

#[test]
fn a_jelly_hops_differently_at_opposite_players() {
    let mut speeds = Vec::new();
    let mut names = |habits| {
        let all = hops_with(habits);
        speeds.extend(all.iter().copied());
        all.into_iter().map(|(hop, _)| hop).collect::<Vec<Hop>>()
    };
    let jumper = names(Habits {
        air: 1.0,
        dash: 0.0,
        near: 1.0,
    });
    let camper = names(Habits {
        air: 0.0,
        dash: 0.0,
        near: 0.0,
    });
    assert!(share(&jumper, Hop::High) > share(&camper, Hop::High) + 0.2);
    assert!(share(&camper, Hop::Long) > share(&jumper, Hop::Long) + 0.2);
    let speed = |hop| speeds.iter().find(|(h, _)| *h == hop).unwrap().1;
    let (pounce, long, high) = (speed(Hop::Pounce), speed(Hop::Long), speed(Hop::High));
    assert!(
        high.y < pounce.y && pounce.y < long.y,
        "upwards is negative"
    );
    assert!(high.x.abs() < pounce.x.abs() && pounce.x.abs() < long.x.abs());
}

#[test]
fn a_jelly_crouches_before_each_hop() {
    for seed in 0..12 {
        let mut world = king(Character::Nico, seed);
        world.player = Player::spawn_as(Cell::new(11, 10).floor(), Character::Nico);
        let (mut crouched, mut was) = ([0; 2], [EnemyState::Walking; 2]);
        for _ in 0..120 * 60 {
            step(&mut world, &Input::default());
            for (i, enemy) in world.enemies().iter().enumerate() {
                match enemy.state() {
                    EnemyState::Crouching { .. } => crouched[i] += 1,
                    EnemyState::Hopping if was[i] != EnemyState::Hopping => {
                        assert!(crouched[i] >= HOPPER_CROUCH_TICKS);
                        crouched[i] = 0;
                    }
                    _ => {}
                }
                was[i] = enemy.state();
            }
        }
    }
}

#[test]
fn habits_are_only_noted_under_an_attack_in_sight() {
    let habits_at = |column: i32, attacks: bool| {
        let mut world = in_arena(Character::Nico, 1);
        world.enemies.clear();
        while !attacked(&world) {
            step(&mut world, &Input::default());
        }
        let boss = world.boss.as_mut().unwrap();
        if !attacks {
            boss.state_for_test(BossState::Roaming { ticks: 100 });
        }
        let x = world.boss().unwrap().aabb().center_x() + column as f32 * TILE;
        world.player = Player::spawn_as(Vec2::new(x, 11.0 * TILE), Character::Nico);
        world.habits = Habits::UNKNOWN;
        world.note_habits();
        *world.habits()
    };
    assert_eq!(habits_at(14, true), Habits::UNKNOWN, "too far");
    assert_eq!(habits_at(4, false), Habits::UNKNOWN, "no attack");
    let (near, away) = (habits_at(4, true), habits_at(8, true));
    assert!(near.air < 0.5 && near.dash < 0.5 && near.near > 0.5);
    assert!(away.near < 0.5);

    // A second player counts as much as the first, and a helper does not.
    for (two_players, air) in [(true, 0.5), (false, near.air)] {
        let party = Party {
            two_players,
            ..Party::both(Character::Nico)
        };
        let level = Arc::new(lab::find("king").unwrap());
        let mut world = World::enter(level, party, Carry::default()).with_seed(1);
        world.player = Player::spawn_as(Cell::new(22, 10).floor(), Character::Nico);
        while !attacked(&world)
            || !matches!(world.boss().unwrap().state(), BossState::Attacking { .. })
        {
            step(&mut world, &Input::default());
        }
        let x = world.boss().unwrap().aabb().center_x() + 4.0 * TILE;
        world.player = Player::spawn_as(Vec2::new(x, 11.0 * TILE), Character::Nico);
        let partner = world.partner.as_mut().unwrap();
        partner.hero = Player::spawn_as(Vec2::new(x, 9.0 * TILE), Character::Lola);
        partner.hero.on_ground = false;
        world.habits = Habits::UNKNOWN;
        world.note_habits();
        assert!((world.habits().air - air).abs() < 1e-6);
    }
}

#[test]
fn nobody_learns_in_the_campaign() {
    let campaign = Campaign::shipped();
    for def in campaign.worlds.iter().flat_map(|w| &w.levels) {
        assert!(!def.level.rules().adaptive, "{}", def.name);
    }
    let level = Arc::new(Level::parse("P...h....\n#########").unwrap());
    let mut world = World::enter(level, Character::Nico, Carry::default());
    let streams = world.fate().clone();
    for _ in 0..600 {
        world.step(&jumper(&world), &mut Vec::new());
    }
    assert_eq!(world.habits(), &Habits::UNKNOWN);
    assert_eq!(world.fate(), &streams);
}

/// Whoever decides on a step has not seen the keys of that step.
#[test]
fn the_keys_being_pressed_change_no_hop() {
    let all = Input {
        jump: true,
        jump_pressed: true,
        dash_pressed: true,
        right: true,
        ..Input::default()
    };
    let mut choices = 0;
    for seed in 0..20 {
        let mut world = king(Character::Lola, seed);
        world.player = Player::spawn_as(Cell::new(11, 10).floor(), Character::Lola);
        for _ in 0..120 * 10 {
            let mut other = world.clone();
            step(&mut other, &all);
            step(&mut world, &Input::default());
            for (one, two) in world.enemies().iter().zip(other.enemies()) {
                if one.is_choosing() && two.is_choosing() {
                    choices += 1;
                    assert_eq!(one.hop, two.hop);
                }
            }
        }
    }
    assert!(choices > 40, "{choices}");
}

/// A hop in sight is an attack like a rush, once it comes down.
#[test]
fn a_hop_is_noted_on_its_way_down() {
    let level = learns("P.........\n.....h....\n##########");
    let mut world = World::enter(level, Character::Lola, Carry::default());
    world.player = Player::spawn_as(Vec2::new(1.5 * TILE, 2.0 * TILE), Character::Lola);
    world.habits = Habits {
        dash: 0.1,
        ..Habits::UNKNOWN
    };
    let (mut noted, mut quiet) = (0, 0);
    for i in 0..600 {
        // Resting from a dash counts as dashing.
        world.player.dash_cooldown = 30;
        let before = world.habits;
        step(&mut world, &Input::default());
        if world.enemies()[0].is_landing() {
            assert!(world.habits.air < before.air && world.habits.dash > before.dash);
            noted += 1;
        } else {
            assert_eq!(world.habits, before, "step {i}");
            quiet += 1;
        }
    }
    assert!(noted > 60 && quiet > 60);

    world.enemies[0].vel.y = 1.0;
    world.enemies[0].state = EnemyState::Hopping;
    world.player.die(DeathCause::Hit);
    let before = world.habits;
    world.note_habits();
    assert_eq!(world.habits, before, "nothing to learn from the dead");
}

/// A choice on the step another jelly comes down ignores what that step shows: the habits
/// are set where one step more changes the weights.
#[test]
fn a_choice_uses_the_steps_before() {
    let level = learns("P.............\n......h.h.....\n##############");
    let mut differs = 0;
    for seed in 0..60 {
        let mut world =
            World::enter(Arc::clone(&level), Character::Nico, Carry::default()).with_seed(seed);
        world.player = Player::spawn_as(Vec2::new(2.5 * TILE, 2.0 * TILE), Character::Nico);
        // The second is resting while the first hops.
        step(&mut world, &Input::default());
        world.enemies[1].state = EnemyState::Resting { ticks: 90 };
        for _ in 0..240 {
            // One step on the ground takes the weight of a high hop down by one.
            world.habits.air = 0.583_34;
            let before = world.clone();
            step(&mut world, &Input::default());
            let chooser = world.enemies().iter().find(|e| e.is_choosing());
            let (true, Some(chooser)) = (world.habits != before.habits, chooser) else {
                continue;
            };
            let draw = |habits: &Habits| {
                let mut stream = before.fate.streams.enemy;
                hops(chooser.id(), habits).draw(&mut stream)
            };
            assert_eq!(chooser.hop(), draw(&before.habits));
            differs += i32::from(draw(&before.habits) != draw(&world.habits));
        }
    }
    assert!(differs > 0, "the test can tell");
}

/// The hop is drawn once, as the crouch starts, and takes from no other stream.
#[test]
fn a_hop_is_settled_as_the_crouch_starts() {
    let mut world = king(Character::Nico, 3);
    world.player = Player::spawn_as(Cell::new(11, 10).floor(), Character::Nico);
    let fate = world.fate.streams.fate;
    let mut draws = 0;
    for _ in 0..120 * 20 {
        let before = world.clone();
        step(&mut world, &Input::default());
        let chose = world.enemies().iter().any(Enemy::is_choosing);
        let drew = world.fate.streams.enemy != before.fate.streams.enemy;
        assert!(chose || !drew);
        draws += i32::from(drew);
        for (now, then) in world.enemies().iter().zip(before.enemies()) {
            assert!(now.is_choosing() || now.hop() == then.hop());
        }
    }
    assert!(draws > 10);
    assert_eq!(world.fate.streams.fate, fate);
}

/// The world and the hops met after 30 s, four tiles from a jelly, by a hero who stays on the
/// ground, or jumps once at each hop, `late` steps after it starts.
fn after_hops(hero: Character, late: u32, jumps: bool, seed: u64) -> (World, Vec<Hop>) {
    let map = "P.....................\n......................\n..........h...........\n######################";
    let mut world = World::enter(learns(map), hero, Carry::default()).with_seed(seed);
    let (mut since, mut met) = (0, Vec::new());
    for _ in 0..120 * 30 {
        let jelly = &world.enemies()[0];
        if jelly.is_choosing() {
            met.push(jelly.hop());
        }
        since = match jelly.state() {
            EnemyState::Hopping => since + 1,
            _ => 0,
        };
        // The same distance each time: only the habit changes.
        if matches!(
            jelly.state(),
            EnemyState::Resting { .. } | EnemyState::Dormant
        ) {
            let x = jelly.aabb().center_x();
            let side = if x > 11.0 * TILE { -4.0 } else { 4.0 };
            world.player = Player::spawn_as(Vec2::new(x + side * TILE, 3.0 * TILE), hero);
        }
        let input = Input {
            jump: jumps && (since > late || !world.player.on_ground()),
            jump_pressed: jumps && since == late + 1,
            ..Input::default()
        };
        step(&mut world, &input);
    }
    (world, met)
}

#[test]
fn a_human_who_jumps_at_each_hop_is_known_to_jump() {
    let party = |hero, late, jumps| {
        let (mut air, mut met) = (Vec::new(), Vec::new());
        for seed in 0..10 {
            let (world, hops) = after_hops(hero, late, jumps, seed);
            air.push(world.habits().air);
            met.extend(hops);
        }
        (air, share(&met, Hop::High))
    };
    for hero in Character::ALL {
        let (air, still) = party(hero, 0, false);
        assert!(air.iter().all(|air| *air < 0.2), "{air:?}");
        for late in [0, 24, 36] {
            let (air, jumper) = party(hero, late, true);
            assert!(air.iter().all(|air| *air > 0.6), "{late}: {air:?}");
            assert!(jumper > still + 0.1, "{late}: {jumper} {still}");
        }
    }
}

#[test]
fn two_neighbours_differ() {
    let level = learns("P....................\n......h.......h......\n#####################");
    let mut long = [0, 0];
    for seed in 0..100 {
        let mut world =
            World::enter(Arc::clone(&level), Character::Nico, Carry::default()).with_seed(seed);
        world.player = Player::spawn_as(Vec2::new(10.5 * TILE, 2.0 * TILE), Character::Nico);
        step(&mut world, &Input::default());
        for (jelly, long) in world.enemies().iter().zip(&mut long) {
            assert!(jelly.is_choosing());
            *long += i32::from(jelly.hop() == Hop::Long);
        }
    }
    assert!((long[0] - long[1]).abs() > 15, "{long:?}");
}

/// Whatever hop comes, somebody who stands still has an answer left 0.3 s after the crouch
/// has started to show it.
#[test]
fn every_hop_can_be_avoided_by_a_human() {
    const LATE: u32 = 36;
    let level = learns("............................\n............................\n............................\n............................\nP.............h.............\n############################");
    let moves = [-1, 0, 1].into_iter().flat_map(|way| {
        [false, true]
            .into_iter()
            .flat_map(move |run| [0, 8, 40].map(|hold| (way, run, hold)))
    });
    for (hero, hop) in Character::ALL
        .into_iter()
        .flat_map(|hero| [Hop::Pounce, Hop::Long, Hop::High].map(|hop| (hero, hop)))
    {
        for away in (30..=220).step_by(5) {
            let mut start = World::enter(Arc::clone(&level), hero, Carry::default());
            let x = start.enemies()[0].aabb().center_x() - away as f32;
            start.player = Player::spawn_as(Vec2::new(x, 5.0 * TILE), hero);
            start.step(&Input::default(), &mut Vec::new());
            assert!(start.enemies()[0].is_choosing());
            start.enemies[0].hop = hop;
            let survives = |(way, run, hold): (i32, bool, u32)| {
                let mut world = start.clone();
                for tick in 0..HOPPER_CROUCH_TICKS + 90 {
                    let on = tick >= LATE;
                    let input = Input {
                        left: on && way < 0,
                        right: on && way > 0,
                        run: on && run,
                        jump: on && tick < LATE + hold,
                        jump_pressed: hold > 0 && tick == LATE,
                        ..Input::default()
                    };
                    let mut events = Vec::new();
                    world.step(&input, &mut events);
                    if events.contains(&GameEvent::PlayerHurt) {
                        return false;
                    }
                }
                true
            };
            assert!(moves.clone().any(survives), "{hero:?} {hop:?} {away}");
        }
    }
}
