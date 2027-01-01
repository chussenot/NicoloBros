//! Recorded runs replay into the same states, and the comparison finds the
//! tick where they do not (`openspec`: replay).

use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::physics::Facing;
use crate::game::replay::{first_difference, Recording};

/// The bot's run of level 1-1 as `character`, and the hashes it had live.
fn bot_run(character: Character) -> (Recording, Vec<u64>) {
    let campaign = Campaign::shipped();
    let level = Arc::clone(&campaign.worlds[0].levels[0].level);
    let mut recording = Recording::new(level, character, Carry::default());
    let mut bot = Autopilot::default();
    let mut live = Vec::new();
    let world = recording.record(120 * 120, |world| {
        live.push(world.state_hash());
        (world.status() == WorldStatus::Playing).then(|| bot.input(world))
    });
    assert_eq!(world.status(), WorldStatus::Complete);
    // The first is from before any input.
    live.remove(0);
    (recording, live)
}

#[test]
fn a_recorded_run_replays_into_the_same_states() {
    for character in Character::ALL {
        let (recording, first) = bot_run(character);
        let second = recording.hashes();
        assert!(first.len() > 1000, "a whole level: {}", first.len());
        assert_eq!(first_difference(&first, &second), None);
        // The hash moves with the world: the clock alone changes it.
        assert!(first.windows(2).all(|w| w[0] != w[1]));
    }
}

#[test]
fn a_changed_input_is_found_at_its_tick() {
    let (recording, _) = bot_run(Character::Nico);
    let mut changed = recording.clone();
    let at = 300;
    changed.inputs[at].left = true;
    changed.inputs[at].right = false;
    assert!(recording.inputs[at].right, "the bot was heading right");
    let tick = first_difference(&recording.hashes(), &changed.hashes());
    assert_eq!(tick, Some(at));
}

#[test]
fn a_change_without_effect_is_no_difference() {
    let (recording, _) = bot_run(Character::Nico);
    let mut changed = recording.clone();
    for input in &mut changed.inputs {
        input.dash_pressed = true;
        input.familiar_pressed = true;
    }
    let tick = first_difference(&recording.hashes(), &changed.hashes());
    assert_eq!(tick, None, "Nico has neither dash nor cat");
}

#[test]
fn a_run_that_stops_early_differs_where_it_stops() {
    assert_eq!(first_difference(&[1, 2, 3], &[1, 2]), Some(2));
    assert_eq!(first_difference(&[], &[]), None);
}

#[test]
fn the_hash_sees_what_nothing_displays() {
    let world = World::new(Level::level1());
    let hash = world.state_hash();
    assert_eq!(hash, world.clone().state_hash());
    let mut other = world.clone();
    other.player.coyote -= 1;
    assert_ne!(hash, other.state_hash(), "coyote time");
    let mut other = world.clone();
    other.player.dash_cooldown = 1;
    assert_ne!(hash, other.state_hash(), "dash cooldown");
    let mut other = world;
    other.player.body.x += f32::EPSILON * 64.0;
    assert_ne!(hash, other.state_hash(), "the last bit of a position");
}

#[test]
fn a_chain_of_techniques_replays_into_the_same_states() {
    // A dash, onto a spring, into a wall, and off it.
    let air = format!("{}#{}\n", ".".repeat(16), ".".repeat(13));
    let map = format!(
        "{}{}P{}#{}\n{}~{}",
        air.repeat(12),
        ".".repeat(2),
        ".".repeat(13),
        ".".repeat(13),
        "#".repeat(10),
        "#".repeat(19)
    );
    let level = Arc::new(Level::parse(&map).unwrap());
    let mut recording = Recording::new(level, Character::Lola, Carry::default());
    let mut live = Vec::new();
    let last = recording.record(240, |world| {
        live.push(world.state_hash());
        let player = world.player();
        Some(Input {
            right: player.facing() == Facing::Right,
            left: player.facing() == Facing::Left,
            run: true,
            jump: true,
            jump_pressed: player.can_rebound(),
            dash_pressed: player.feet().x > 7.0 * TILE && player.facing() == Facing::Right,
            ..Input::default()
        })
    });
    live.remove(0);
    live.push(last.state_hash());

    let mut chain = Vec::new();
    recording.replay(|_, events| {
        chain.extend(events.iter().filter_map(|e| match e {
            GameEvent::DashStarted { .. } => Some("dash"),
            GameEvent::Sprung { .. } => Some("spring"),
            GameEvent::Rebounded { .. } => Some("rebound"),
            _ => None,
        }))
    });
    assert_eq!(chain[..3], ["dash", "spring", "rebound"], "{chain:?}");
    assert_eq!(first_difference(&live, &recording.hashes()), None);
}
