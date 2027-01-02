//! Dice's bets, and the room of chance (`openspec`: dice, and the gate of phase 3).

use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::dice::{Bet, BetState};
use crate::game::fate::ZoneState;
use crate::game::level::LevelError;
use crate::game::replay::Recording;

/// Three bets two tiles above the head, and Dice.
const TABLE: &str = "\
............
............
..$...$...$.
............
............
P..........D
############";

const JUMP: Input = Input {
    right: false,
    jump: true,
    jump_pressed: true,
    ..RIGHT
};

/// Under bet `i`, with `coins`.
fn under(i: usize, coins: u32, seed: u64) -> World {
    let level = Arc::new(Level::parse(TABLE).unwrap());
    let mut world = World::enter(level, Character::Nico, Carry::default()).with_seed(seed);
    world.coin_count = coins;
    place_under(&mut world, i);
    world
}

fn place_under(world: &mut World, i: usize) {
    let at = Cell::new(2 + 4 * i as i32, 5).floor();
    world.player = Player::spawn_as(at, Character::Nico);
}

/// A full jump, and the bets it played or was refused.
fn jump(world: &mut World) -> Vec<GameEvent> {
    let mut events = Vec::new();
    world.step(&JUMP, &mut events);
    for _ in 0..120 {
        let held = Input {
            jump_pressed: false,
            ..JUMP
        };
        world.step(&held, &mut events);
    }
    events.retain(|e| {
        matches!(
            e,
            GameEvent::BetPlayed { .. } | GameEvent::BetRefused { .. }
        )
    });
    events
}

#[test]
fn a_bet_takes_the_stake_and_pays_the_prize() {
    const SEEDS: u32 = 300;
    for (i, bet) in Bet::ALL.into_iter().enumerate() {
        let (stake, prize) = bet.terms(20).unwrap();
        let (mut won, mut lost) = (0, 0);
        for seed in 0..SEEDS {
            let mut world = under(i, 20, u64::from(seed));
            let before = world.fate().streams;
            let events = jump(&mut world);
            let [GameEvent::BetPlayed {
                won: win, coins, ..
            }] = events[..]
            else {
                panic!("one bet: {events:?}")
            };
            let (state, left, moved) = if win {
                won += 1;
                (BetState::Won, 20 - stake + prize, prize - stake)
            } else {
                lost += 1;
                (BetState::Lost, 20 - stake, stake)
            };
            assert_eq!(world.coin_count, left, "{bet:?}");
            assert_eq!(coins, moved);
            let streams = &world.fate().streams;
            assert_ne!(streams.fate, before.fate);
            assert_eq!(
                (&streams.world, &streams.encounter, &streams.enemy),
                (&before.world, &before.encounter, &before.enemy)
            );
            assert_eq!(world.fate().bets()[i], state);
            // Good for one.
            assert!(jump(&mut world).is_empty());
            assert_eq!(world.coin_count, left);
        }
        // At the odds on the block, within four standard deviations.
        let p = f64::from(bet.odds()) / 100.0;
        let deviation = (f64::from(SEEDS) * p * (1.0 - p)).sqrt();
        let off = (f64::from(won) - f64::from(SEEDS) * p).abs();
        assert!(off <= 4.0 * deviation, "{bet:?}: {won} won, {lost} lost");
    }
}

#[test]
fn a_bet_out_of_reach_draws_and_takes_nothing() {
    for i in 0..3 {
        let mut world = under(i, 0, 1);
        let before = world.fate().clone();
        assert!(matches!(
            jump(&mut world)[..],
            [GameEvent::BetRefused { .. }]
        ));
        assert_eq!(world.fate(), &before);
        world.coin_count = 50;
        place_under(&mut world, i);
        assert!(matches!(
            jump(&mut world)[..],
            [GameEvent::BetPlayed { .. }]
        ));
    }
}

#[test]
fn a_helper_makes_no_bet_and_a_second_player_does() {
    let second_jumps = |party: Party| {
        let level = Arc::new(Level::parse(TABLE).unwrap());
        let mut world = World::enter(level, party, Carry::default());
        world.coin_count = 20;
        let partner = world.partner.as_mut().unwrap();
        partner.hero = Player::spawn_as(Cell::new(2, 5).floor(), Character::Lola);
        partner.hero.vel.y = -700.0;
        partner.hero.on_ground = false;
        let mut events = Vec::new();
        let held = Input {
            second: Pad {
                jump: true,
                ..Pad::NONE
            },
            ..Input::default()
        };
        for _ in 0..30 {
            world.step(&held, &mut events);
        }
        events
            .iter()
            .any(|e| matches!(e, GameEvent::BetPlayed { .. }))
    };
    assert!(second_jumps(Party::two_players(Character::Nico)));
    assert!(!second_jumps(Party::both(Character::Nico)));
}

#[test]
fn dice_comes_with_three_bets() {
    for map in ["P.D\n###", "P$.\n###", "PDD\n$$$", "P$D\n$.."] {
        assert_eq!(Level::parse(map), Err(LevelError::Dice), "{map}");
    }
}

#[test]
fn nobody_bets_by_running_past() {
    for i in 0..3 {
        // From every place to take off, both ways.
        for from in 0..40 {
            for way in [1.0, -1.0] {
                let mut world = under(i, 20, 1);
                world.player.body.x += way * (from as f32 * 4.0 - 100.0);
                let speed = if from % 2 == 0 { 210.0 } else { 330.0 };
                world.player.vel.x = way * speed;
                let mut events = Vec::new();
                for t in 0..60 {
                    let input = Input {
                        right: way > 0.0,
                        left: way < 0.0,
                        run: from % 2 == 1,
                        jump_pressed: t == 0,
                        ..JUMP
                    };
                    world.step(&input, &mut events);
                }
                assert_eq!(world.coin_count, 20, "bet {i} from {from}");
                assert_eq!(world.fate().bets(), &[BetState::Open; 3]);
            }
        }
    }
}

#[test]
fn a_bet_stays_played_after_a_lost_life() {
    let mut world = under(0, 20, 1);
    assert_eq!(jump(&mut world).len(), 1);
    world.time_left_ticks = 1;
    while world.lives() == world::START_LIVES || world.player().is_dead() {
        world.step(&Input::default(), &mut Vec::new());
    }
    place_under(&mut world, 0);
    assert!(jump(&mut world).is_empty());
}

#[test]
fn dice_needs_a_floor() {
    let floating = Level::parse("$$$.....D...\n............\nP.C........G\n############").unwrap();
    assert!(floating
        .validate()
        .unwrap_err()
        .to_string()
        .contains("Dice"));
}

/// Plays the fate lab with the bot, which neither bets, shakes nor slams.
fn refuse(hero: Character, seed: u64) -> World {
    let level = Arc::new(lab::find("fate").unwrap());
    let mut run = Recording::new(level, hero, Carry::default());
    run.seed = seed;
    let mut bot = Autopilot::default();
    run.record(60 * 120, |world| {
        let playing = world.status() == WorldStatus::Playing;
        playing.then(|| Input {
            slam_pressed: false,
            shake_pressed: false,
            ..bot.input(world)
        })
    })
}

#[test]
fn the_fate_room_is_finished_without_a_bet_whatever_chance_says() {
    let level = lab::find("fate").unwrap();
    assert_eq!(level.zones().len(), 3);
    assert!(level.dice_cell().is_some());
    let mut seen = std::collections::BTreeSet::new();
    for hero in Character::ALL {
        for seed in 0..300 {
            let world = refuse(hero, seed);
            seen.insert(format!("{:?}", world.fate().zones()));
            assert_eq!(world.exit(), Some(Exit::Goal), "{hero:?} {seed}");
            assert_eq!(world.lives(), world::START_LIVES, "{hero:?} {seed}");
            assert_eq!(world.fate().bets(), &[BetState::Open; 3]);
            let anchored = |z: &ZoneState| matches!(z, ZoneState::Anchored(_));
            assert!(!world.fate().zones().iter().any(anchored));
        }
    }
    assert_eq!(seen.len(), 27, "every room chance can make");
}

#[test]
fn a_run_with_zones_a_shake_and_a_bet_replays() {
    let carry = Carry {
        coins: 20,
        ..Carry::default()
    };
    let level = Arc::new(lab::find("fate").unwrap());
    let mut run = Recording::new(level, Character::Nico, carry);
    run.seed = 4;
    let mut hashes = Vec::new();
    let mut heard = Vec::new();
    let mut last = run.start();
    let world = run.record(1200, |world| {
        if world.tick() > 0 {
            hashes.push(world.state_hash());
        }
        let bet = world.fate().bets()[0] != BetState::Open;
        // Under the first bet and up, then on to where the first zone is seen.
        let to = if bet { 14.0 } else { 4.5 } * TILE;
        let x = world.player().center().x;
        let there = (x - to).abs() < 6.0;
        let input = Input {
            right: !there && x < to,
            left: !there && x > to,
            jump: there && !bet,
            jump_pressed: there && !bet && world.tick() % 90 == 0,
            shake_pressed: there && bet && world.tick() % 200 == 0,
            ..Input::default()
        };
        last.step(&input, &mut heard);
        Some(input)
    });
    hashes.push(world.state_hash());
    assert!(heard.contains(&GameEvent::Shaken));
    let bet = |e: &GameEvent| matches!(e, GameEvent::BetPlayed { .. });
    assert!(heard.iter().any(bet));
    assert_eq!(run.hashes(), hashes, "at every tick");
}
