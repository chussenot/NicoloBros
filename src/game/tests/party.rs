//! Two heroes and one player (`openspec`: party).

use super::*;
use crate::game::autopilot::Autopilot;
use crate::game::familiar::FOLLOW_STEPS;
use crate::game::party::{HELPER_PATIENCE, HELPER_REACH_X, HELPER_REACH_Y, LAUNCH_REACH};
use crate::game::player::DEATH_TICKS;
use crate::game::replay::{first_difference, Recording};
use crate::game::world::MAX_HEARTS;

const NOTHING: Input = Input {
    right: false,
    ..RIGHT
};
const SWITCH: Input = Input {
    switch_pressed: true,
    ..NOTHING
};
const WAIT: Input = Input {
    wait_pressed: true,
    ..NOTHING
};

const FLAT: &str = "\
............................................................
............................................................
............................................................
............................................................
............................................................
............................................................
....P.......................................................
############################################################";

fn both(map: &str, lead: Character) -> World {
    let level = Arc::new(Level::parse(map).unwrap());
    World::enter(level, Party::both(lead), Carry::default())
}

fn step(world: &mut World, input: Input) -> Vec<GameEvent> {
    let mut events = Vec::new();
    world.step(&input, &mut events);
    events
}

fn steps(world: &mut World, input: Input, n: u32) -> Vec<GameEvent> {
    (0..n).flat_map(|_| step(world, input)).collect()
}

fn gap(world: &World) -> f32 {
    (world.partner().unwrap().feet().x - world.player().feet().x).abs()
}

/// Puts the partner down with their feet at (`x`, `y`), still.
fn place(world: &mut World, x: f32, y: f32) {
    let hero = &mut world.partner.as_mut().unwrap().hero;
    *hero = Player::spawn_as(Vec2::new(x, y), hero.character());
}

fn joined(events: &[GameEvent]) -> bool {
    let is = |e: &GameEvent| matches!(e, GameEvent::HelperJoined { .. });
    events.iter().any(is)
}

#[test]
fn a_switch_hands_over_at_once_and_moves_nobody() {
    let mut world = both(FLAT, Character::Nico);
    steps(&mut world, RIGHT, 60);
    // The partner in the middle of a jump.
    let partner = &mut world.partner.as_mut().unwrap().hero;
    partner.body.y -= 60.0;
    partner.on_ground = false;
    partner.coyote = 0;
    partner.vel = Vec2::new(150.0, -200.0);
    let (nico, lola) = (world.player.clone(), partner.clone());
    world.command_party(&SWITCH, &mut Vec::new());
    assert_eq!(world.player, lola);
    assert_eq!(world.partner().unwrap(), &nico);

    // And the keys of that very step are hers.
    let held = Input {
        left: true,
        ..NOTHING
    };
    step(&mut world, held);
    assert!(world.player().velocity().x < lola.velocity().x);
    assert_eq!(world.player().character(), Character::Lola);
}

#[test]
fn alone_the_party_keys_do_nothing() {
    for hero in Character::ALL {
        let level = Arc::new(Level::parse(FLAT).unwrap());
        let mut run = Recording::new(level, hero, Carry::default());
        run.inputs = vec![RIGHT; 120];
        let plain = run.hashes();
        for (i, input) in run.inputs.iter_mut().enumerate() {
            input.switch_pressed = i % 3 == 0;
            input.wait_pressed = i % 4 == 0;
        }
        assert_eq!(first_difference(&plain, &run.hashes()), None);
    }
}

#[test]
fn the_helper_follows_and_rests_without_ever_reappearing() {
    for lead in Character::ALL {
        let mut world = both(FLAT, lead);
        let run = Input { run: true, ..RIGHT };
        let mut events = steps(&mut world, run, 480);
        assert!(gap(&world) < HELPER_REACH_X, "{lead:?}: {}", gap(&world));
        events.extend(steps(&mut world, NOTHING, 1200));
        assert!(!joined(&events), "{lead:?}");
        let gap = gap(&world);
        assert!((20.0..60.0).contains(&gap), "{lead:?}: {gap} px apart");
        assert_eq!(world.partner().unwrap().velocity(), Vec2::ZERO);
    }
}

#[test]
fn the_helper_cannot_be_hurt_nor_take_anything() {
    let map = FLAT.replace("....P....", "..o.P.C.^");
    // The checkpoint and the coin are the partner's for the taking; the spikes too.
    let mut world = both(&map, Character::Nico);
    step(&mut world, WAIT);
    for x in [2.5, 6.5, 8.5] {
        place(&mut world, x * TILE, 7.0 * TILE);
        steps(&mut world, NOTHING, 30);
    }
    assert_eq!((world.hearts(), world.coin_count()), (MAX_HEARTS, 0));
    assert!(!world.checkpoints()[0].activated());
}

#[test]
fn the_helper_comes_back_from_a_pit_once_the_hero_stands() {
    let map = FLAT.replace("##########", "#######...");
    let mut world = both(&map, Character::Lola);
    place(&mut world, 8.5 * TILE, 7.0 * TILE);
    world.partner.as_mut().unwrap().hero.on_ground = false;
    // She stays in the air as long as he falls: nobody to come back to.
    let lives = world.lives();
    let mut events = Vec::new();
    while world.partner().is_some() {
        world.player.body.y = 3.0 * TILE;
        world.player.on_ground = false;
        world.player.vel = Vec2::ZERO;
        events.extend(step(&mut world, NOTHING));
    }
    assert!(!joined(&events));
    assert_eq!(step(&mut world, SWITCH).len(), 0, "nobody to switch to");
    while !world.player().on_ground() {
        events.extend(step(&mut world, NOTHING));
    }
    assert!(joined(&events));
    assert_eq!(
        world.partner().unwrap().feet().y,
        world.player().feet().y,
        "where she stands"
    );
    assert_eq!(world.lives(), lives);
}

#[test]
fn left_behind_the_helper_is_back_in_time() {
    // A wall six tiles high between them: no hero jumps it.
    let wall = FLAT
        .replace(
            "............................................................",
            "..........#.................................................",
        )
        .replace("....P.....", "....P.....#");
    let wall: String = wall.lines().map(|l| format!("{:.60}\n", l)).collect();
    let mut world = both(&wall, Character::Nico);
    world.player.body.x = 20.0 * TILE;
    let mut events = Vec::new();
    for tick in 1..=HELPER_PATIENCE {
        assert!(!joined(&events), "too soon: tick {tick}");
        events.extend(step(&mut world, NOTHING));
    }
    assert!(joined(&events));
    assert!(gap(&world) < 1.0);

    // A count that a wait interrupts starts again.
    let mut world = both(&wall, Character::Nico);
    world.partner.as_mut().unwrap().lost = HELPER_PATIENCE - 2;
    step(&mut world, WAIT);
    assert_eq!(world.partner.as_ref().unwrap().lost, 0);

    // Above and out of reach counts as well.
    let mut world = both(&wall, Character::Nico);
    let high = HELPER_REACH_Y + 1.0;
    world.partner.as_mut().unwrap().lost = HELPER_PATIENCE - 2;
    place(&mut world, 4.5 * TILE, 7.0 * TILE - high);
    world.partner.as_mut().unwrap().hero.vel.y = -50.0;
    step(&mut world, NOTHING);
    assert_eq!(world.partner.as_ref().unwrap().lost, HELPER_PATIENCE - 1);
}

#[test]
fn a_waiting_hero_stays_however_far_the_other_goes() {
    let mut world = both(FLAT, Character::Nico);
    steps(&mut world, RIGHT, 30);
    step(&mut world, WAIT);
    step(&mut world, SWITCH);
    steps(&mut world, NOTHING, 20);
    let nico = world.partner().unwrap().feet();
    let run = Input { run: true, ..RIGHT };
    let events = steps(&mut world, run, 600);
    assert!(world.partner_waits() && !joined(&events));
    assert_eq!(world.partner().unwrap().feet(), nico);
    assert!(gap(&world) > 20.0 * TILE);
    // Called, he comes.
    step(&mut world, WAIT);
    let events = steps(&mut world, NOTHING, HELPER_PATIENCE + 1);
    assert!(joined(&events) || gap(&world) < HELPER_REACH_X);
}

#[test]
fn a_lost_life_brings_both_back_and_ends_the_wait() {
    let mut world = both(FLAT, Character::Lola);
    step(&mut world, WAIT);
    steps(&mut world, RIGHT, 200);
    world.time_left_ticks = 1;
    steps(&mut world, NOTHING, DEATH_TICKS + 2);
    assert!(!world.partner_waits());
    assert_eq!(world.player().character(), Character::Lola);
    assert_eq!(world.partner().unwrap().character(), Character::Nico);
    assert_eq!(world.player().feet(), world.respawn_point());
    assert!(gap(&world) < 24.0);
}

#[test]
fn a_switch_into_danger_is_refused() {
    let map = "\
............
............
....P..w....
#######..^##
#######..###";
    let refused = |put: &dyn Fn(&mut World)| {
        let mut world = both(map, Character::Nico);
        step(&mut world, WAIT);
        put(&mut world);
        let before = world.player.character();
        world.command_party(&SWITCH, &mut Vec::new());
        world.player.character() == before
    };
    assert!(!refused(&|_| {}), "safe ground");
    assert!(refused(&|w| place(w, 8.0 * TILE, 2.0 * TILE)), "a pit");
    assert!(
        refused(&|w| place(w, 9.5 * TILE, 4.0 * TILE - 2.0)),
        "spikes"
    );
    let on_enemy = |w: &mut World| {
        let at = w.enemies()[0].feet();
        place(w, at.x, at.y);
    };
    assert!(refused(&on_enemy), "an enemy");
    assert!(refused(&|w| w.player.hurt(0.0)), "stunned");
    assert!(
        refused(&|w| w.player.die(DeathCause::Hit)),
        "the played hero is dead"
    );
}

#[test]
fn the_time_after_a_hit_goes_with_the_player() {
    let mut world = both(FLAT, Character::Nico);
    world.player.invuln = 100;
    step(&mut world, SWITCH);
    assert!(world.player().is_invulnerable());
    assert!(!world.partner().unwrap().is_invulnerable());
}

#[test]
fn the_cat_stays_with_lola() {
    let map = FLAT.replace("....P.......", "....P....w..");
    let mut world = both(&map, Character::Lola);
    step(&mut world, WAIT);
    step(&mut world, SWITCH);
    let run = Input { run: true, ..RIGHT };
    steps(&mut world, run, 20);
    let call = Input {
        familiar_pressed: true,
        ..NOTHING
    };
    let events = step(&mut world, call);
    assert!(!events
        .iter()
        .any(|e| matches!(e, GameEvent::CatSent { .. })));
    steps(&mut world, NOTHING, 2 * FOLLOW_STEPS as u32);
    let (cat, lola) = (world.familiar().unwrap(), world.partner().unwrap());
    assert_eq!(lola.character(), Character::Lola);
    assert!((cat.feet().x - lola.feet().x).abs() < 40.0);
}

#[test]
fn a_slam_goes_on_after_a_switch() {
    let map = "\
............
............
............
............
P...........
###XXXX#####
#..........#
############";
    let mut world = both(map, Character::Nico);
    step(&mut world, WAIT);
    let nico = &mut world.player;
    nico.body.x = 4.0 * TILE;
    nico.body.y = 2.0 * TILE;
    nico.on_ground = false;
    nico.coyote = 0;
    let slam = Input {
        slam_pressed: true,
        ..NOTHING
    };
    step(&mut world, slam);
    let mut events = step(&mut world, SWITCH);
    assert_eq!(world.player().character(), Character::Lola);
    events.extend(steps(&mut world, NOTHING, 40));
    let broke = |e: &GameEvent| matches!(e, GameEvent::BlockBroken { .. });
    assert!(events.iter().any(broke));
}

#[test]
fn the_helper_changes_nothing_for_the_bot() {
    let campaign = Campaign::shipped();
    for name in ["1-1", "1-3", "2-2", "3-1"] {
        let (w, l) = campaign.find(name).unwrap();
        let level = &campaign.worlds[w].levels[l].level;
        for lead in Character::ALL {
            let mut alone = World::enter(Arc::clone(level), lead, Carry::default());
            let mut pair = World::enter(Arc::clone(level), Party::both(lead), Carry::default());
            let mut bot = Autopilot::default();
            let (mut heard, mut with) = (Vec::new(), Vec::new());
            while alone.status() == WorldStatus::Playing {
                let input = bot.input(&pair);
                alone.step(&input, &mut heard);
                pair.step(&input, &mut with);
                assert_eq!(alone.player(), pair.player(), "{name} as {lead:?}");
            }
            // The cat comes along with both, whoever is played.
            let cat = |e: &GameEvent| {
                matches!(
                    e,
                    GameEvent::CatSent { .. }
                        | GameEvent::CatStruck { .. }
                        | GameEvent::CatPuffed { .. }
                        | GameEvent::CatIdle { .. }
                )
            };
            for events in [&mut heard, &mut with] {
                events.retain(|e| !cat(e) && !matches!(e, GameEvent::HelperJoined { .. }));
            }
            assert_eq!(heard, with, "{name} as {lead:?}");
            assert_eq!(pair.status(), WorldStatus::Complete);
            assert_eq!(alone.carry(), pair.carry());
        }
    }
}

#[test]
fn a_run_with_both_heroes_replays() {
    let campaign = Campaign::shipped();
    let (w, l) = campaign.find("1-2").unwrap();
    let level = Arc::clone(&campaign.worlds[w].levels[l].level);
    let mut run = Recording::new(level, Party::both(Character::Nico), Carry::default());
    let mut live = Vec::new();
    let mut bot = Autopilot::default();
    let mut switches = 0;
    let last = run.record(2400, |world| {
        live.push(world.state_hash());
        let mut input = bot.input(world);
        let tick = world.tick();
        input.wait_pressed = tick % 700 == 350 || tick % 700 == 450;
        input.switch_pressed = tick % 500 == 499;
        switches += u32::from(input.switch_pressed && world.can_switch());
        Some(input)
    });
    live.remove(0);
    live.push(last.state_hash());
    assert!(switches >= 2, "{switches}");
    assert_eq!(first_difference(&live, &run.hashes()), None);
}

/// `lead`'s feet on (`x`, `y`), the other hero's on (`hx`, `hy`), in tiles.
fn apart(map: &str, lead: Character, (x, y): (f32, f32), (hx, hy): (f32, f32)) -> World {
    let mut world = both(map, lead);
    world.player = Player::spawn_as(Vec2::new(x * TILE, y * TILE), lead);
    place(&mut world, hx * TILE, hy * TILE);
    steps(&mut world, NOTHING, 2);
    world
}

/// Ledges of every height a level has, and a wall close to the hero.
#[test]
fn nobody_hops_in_place_for_ever() {
    let ground = 9.0;
    for lead in Character::ALL {
        for high in 1..=6 {
            for dx in [0.5, 1.1, 1.6, 3.0] {
                let mut rows = vec![".".repeat(20); 9];
                for row in rows.iter_mut().skip(9 - high) {
                    row.replace_range(10.., "##########");
                }
                rows[8].replace_range(1..2, "P");
                rows.push("#".repeat(20));
                let top = ground - high as f32;
                let mut world = apart(&rows.join("\n"), lead, (10.5, top), (10.5 - dx, ground));
                let what = format!("{lead:?}, {high} tiles up, {dx} tiles away");
                steps(&mut world, NOTHING, 2 * HELPER_PATIENCE);
                let events = steps(&mut world, NOTHING, 240);
                assert!(!joined(&events), "{what}: settled by now");
                let helper = world.partner().unwrap();
                assert!(
                    helper.on_ground() && helper.velocity() == Vec2::ZERO,
                    "{what}"
                );
                assert!(gap(&world) < HELPER_REACH_X, "{what}");
                let down = (helper.feet().y - world.player().feet().y).abs();
                assert!(down <= TILE, "{what}: {down} px below");
            }
        }
    }
}

#[test]
fn a_wall_close_by_does_not_keep_them_apart() {
    let wall = [".....#......"; 8].join("\n") + "\n.P...#......\n############";
    for lead in Character::ALL {
        let mut world = apart(&wall, lead, (8.0, 9.0), (4.5, 9.0));
        let events = steps(&mut world, NOTHING, HELPER_PATIENCE + 10);
        assert!(joined(&events), "{lead:?}");
    }
}

#[test]
fn a_switch_in_the_middle_of_a_jump_keeps_the_jump() {
    let rise = |switch: bool| {
        let mut world = both(FLAT, Character::Nico);
        step(&mut world, WAIT);
        let hero = &mut world.partner.as_mut().unwrap().hero;
        hero.vel.y = -700.0;
        hero.on_ground = false;
        hero.coyote = 0;
        hero.jump_rising = true;
        if switch {
            step(&mut world, SWITCH);
        } else {
            hero.jump_kept = true;
            step(&mut world, NOTHING);
        }
        let mut top = f32::MAX;
        for _ in 0..60 {
            step(&mut world, NOTHING);
            let lola = if switch {
                world.player()
            } else {
                world.partner().unwrap()
            };
            top = top.min(lola.feet().y);
        }
        top
    };
    assert_eq!(rise(true), rise(false));
}

#[test]
fn a_press_takes_the_jump_over() {
    let mut world = both(FLAT, Character::Nico);
    let hero = &mut world.partner.as_mut().unwrap().hero;
    hero.vel.y = -700.0;
    hero.on_ground = false;
    hero.coyote = 0;
    hero.jump_rising = true;
    step(&mut world, SWITCH);
    let hold = Input {
        jump: true,
        ..NOTHING
    };
    step(&mut world, hold);
    assert!(world.player().velocity().y < -600.0);
    step(&mut world, NOTHING);
    assert!(world.player().velocity().y > -400.0, "let go: cut short");
}

#[test]
fn harm_about_to_come_refuses_a_switch_and_so_does_a_fall() {
    let map = "\
............
............
............
P...........
######..^###
######..####";
    let allowed = |x: f32, y: f32, fall: f32| {
        let mut world = both(map, Character::Nico);
        step(&mut world, WAIT);
        place(&mut world, x * TILE, y * TILE);
        let hero = &mut world.partner.as_mut().unwrap().hero;
        hero.on_ground = false;
        hero.vel.y = fall;
        let there = world.can_switch();
        // The same place for the hero who is played: no way out either.
        let partner = world.partner.as_mut().unwrap();
        std::mem::swap(&mut world.player, &mut partner.hero);
        assert_eq!(world.can_switch(), there, "{x} {y}");
        there
    };
    assert!(allowed(2.5, 2.0, 0.0), "over the ground");
    assert!(!allowed(7.0, 2.0, 0.0), "over a pit");
    assert!(!allowed(8.5, 1.0, 0.0), "high over spikes");
    assert!(!allowed(8.5, 4.4, 400.0), "on the point of landing on them");

    let mut world = both(&FLAT.replace("....P.....", "....P...w."), Character::Nico);
    step(&mut world, WAIT);
    let enemy = world.enemies()[0].aabb();
    place(&mut world, enemy.left() - 15.0, 7.0 * TILE);
    assert!(!world.can_switch(), "an enemy a step away");
    place(&mut world, enemy.left() - 60.0, 7.0 * TILE);
    assert!(world.can_switch());
}

#[test]
fn a_helper_out_of_reach_stays_in_the_level_until_the_hero_lands() {
    let mut world = both(FLAT, Character::Nico);
    place(&mut world, 30.0 * TILE, 7.0 * TILE);
    world.partner.as_mut().unwrap().lost = HELPER_PATIENCE;
    world.player.body.y = 2.0 * TILE;
    world.player.on_ground = false;
    step(&mut world, NOTHING);
    assert!(world.partner().is_some() && world.can_switch());
    // Told to wait meanwhile, they do.
    step(&mut world, WAIT);
    let events = steps(&mut world, NOTHING, 120);
    assert!(world.player().on_ground() && !joined(&events));
    assert!(world.partner_waits());
}

#[test]
fn making_room_the_helper_keeps_out_of_spikes() {
    for lead in Character::ALL {
        for map in ["...^P.......", "....P^......", "...^P^......"] {
            let map = format!("............\n............\n{map}\n############");
            let mut world = both(&map, lead);
            steps(&mut world, NOTHING, 600);
            assert!(world.can_switch(), "{lead:?}\n{map}");
        }
    }
}

#[test]
fn an_enemy_and_the_goal_are_nothing_to_the_helper() {
    let map = FLAT.replace("....P.......", "....P..wG...");
    let mut world = both(&map, Character::Nico);
    step(&mut world, WAIT);
    let (enemy, goal) = (world.enemies()[0].feet(), world.goal().unwrap().base());
    place(&mut world, goal.x, goal.y);
    steps(&mut world, NOTHING, 30);
    assert_eq!(world.status(), WorldStatus::Playing);
    // Falling on an enemy neither hurts nor stomps.
    place(&mut world, enemy.x, enemy.y - 60.0);
    let events = steps(&mut world, NOTHING, 40);
    let stomped = |e: &GameEvent| matches!(e, GameEvent::EnemyStomped { .. });
    assert!(!events.iter().any(stomped));
    assert_eq!(world.hearts(), MAX_HEARTS);
}

#[test]
fn the_hash_sees_what_the_helper_remembers() {
    let world = both(FLAT, Character::Nico);
    let changed = |change: &dyn Fn(&mut crate::game::party::Partner)| {
        let mut other = world.clone();
        change(other.partner.as_mut().unwrap());
        other.state_hash() != world.state_hash()
    };
    assert!(!changed(&|_| {}));
    assert!(changed(&|p| p.lost += 1));
    assert!(changed(&|p| p.wait = true));
    assert!(changed(&|p| p.away = true));
    assert!(changed(&|p| p.hero.vel.x += 1.0));
}

const SLAM: Input = Input {
    slam_pressed: true,
    ..NOTHING
};
/// The row of [`FLAT`]'s floor, px.
const FLOOR: f32 = 7.0 * TILE;

/// Nico in the air at column 10, Lola waiting `gap` px to his right.
fn about_to_slam(lead: Character, gap: f32) -> World {
    let mut world = both(FLAT, lead);
    step(&mut world, WAIT);
    let lola = Player::spawn_as(Vec2::new(10.0 * TILE + gap, FLOOR), Character::Lola);
    let mut nico = Player::spawn_as(Vec2::new(10.0 * TILE, FLOOR - 60.0), Character::Nico);
    nico.on_ground = false;
    let partner = &mut world.partner.as_mut().unwrap().hero;
    (world.player, *partner) = match lead {
        Character::Nico => (nico, lola),
        Character::Lola => (lola, nico),
    };
    world
}

/// The highest Lola's feet get above the floor.
fn lola_rises(world: &mut World, inputs: impl Fn(usize) -> Input) -> (f32, Vec<GameEvent>) {
    let (mut top, mut events) = (0.0_f32, Vec::new());
    for t in 0..120 {
        events.extend(step(world, inputs(t)));
        let heroes = [Some(world.player()), world.partner()];
        let lola = heroes.into_iter().flatten();
        let lola = lola.filter(|h| h.character() == Character::Lola);
        top = lola.fold(top, |top, h| top.max(FLOOR - h.feet().y));
    }
    (top, events)
}

fn launches(events: &[GameEvent]) -> usize {
    let is = |e: &&GameEvent| matches!(e, GameEvent::Launched { .. });
    events.iter().filter(is).count()
}

#[test]
fn a_slam_beside_lola_throws_her_higher_than_she_jumps() {
    let mut world = about_to_slam(Character::Lola, 200.0);
    let run_up = |t| Input {
        jump: t >= 60,
        jump_pressed: t == 60,
        run: true,
        ..RIGHT
    };
    let (jump, _) = lola_rises(&mut world, run_up);
    assert!(jump > 120.0, "her best jump: {jump}");

    let mut world = about_to_slam(Character::Nico, 50.0);
    let (rise, events) = lola_rises(&mut world, |t| if t == 0 { SLAM } else { NOTHING });
    assert_eq!(launches(&events), 1);
    assert!(rise > jump + TILE, "{rise}, {jump}");
    assert!(world.partner_waits(), "she waits on, where she comes down");
}

#[test]
fn lola_is_played_in_the_air_after_a_launch_and_a_switch() {
    let mut world = about_to_slam(Character::Nico, 50.0);
    let (rise, events) = lola_rises(&mut world, |t| match t {
        0 => SLAM,
        20 => SWITCH,
        21.. => RIGHT,
        _ => NOTHING,
    });
    assert_eq!(launches(&events), 1);
    assert_eq!(world.player().character(), Character::Lola);
    assert!(rise > 200.0, "the switch does not cut it: {rise}");
    assert!(world.player().feet().x > 10.0 * TILE + 100.0);
}

#[test]
fn a_slam_left_by_a_switch_launches_the_lola_who_is_played() {
    let mut world = about_to_slam(Character::Nico, 50.0);
    step(&mut world, SLAM);
    step(&mut world, SWITCH);
    assert_eq!(world.player().character(), Character::Lola);
    world.player.vel.x = 150.0;
    let mut launched = false;
    for _ in 0..20 {
        let before = world.player().velocity().x;
        if launches(&step(&mut world, RIGHT)) == 1 {
            launched = true;
            assert!(world.player().velocity().x >= before, "her speed is kept");
            assert!(world.player().velocity().y < 0.0);
        }
    }
    assert!(launched);
}

#[test]
fn a_slam_far_from_lola_or_on_another_floor_does_nothing_to_her() {
    let slam = |t| if t == 0 { SLAM } else { NOTHING };
    let mut world = about_to_slam(Character::Nico, LAUNCH_REACH + 1.0);
    assert_eq!(launches(&lola_rises(&mut world, slam).1), 0);

    let ledge = FLAT.replace("....P......", "....P.....#");
    let world = about_to_slam(Character::Nico, 50.0);
    let level = Level::parse(&ledge).unwrap();
    let mut on_ledge = World::enter(
        Arc::new(level),
        Party::both(Character::Nico),
        Carry::default(),
    );
    step(&mut on_ledge, WAIT);
    on_ledge.player = world.player().clone();
    on_ledge.player.body.x = 9.0 * TILE - 4.0;
    place(&mut on_ledge, 10.5 * TILE, FLOOR - TILE);
    assert_eq!(launches(&lola_rises(&mut on_ledge, slam).1), 0);

    // No slam, no launch: a plain landing is not enough.
    let mut world = about_to_slam(Character::Nico, 50.0);
    assert_eq!(launches(&lola_rises(&mut world, |_| NOTHING).1), 0);
}

#[test]
fn a_launch_takes_over_a_jump_pressed_a_little_early() {
    let jump = Input {
        jump: true,
        jump_pressed: true,
        ..NOTHING
    };
    // He lands on tick 6.
    for early in 2..6 {
        let mut world = about_to_slam(Character::Nico, -50.0);
        let (rise, events) = lola_rises(&mut world, |t| match t {
            0 => SLAM,
            1 => SWITCH,
            _ if t == early => jump,
            _ => NOTHING,
        });
        assert_eq!(launches(&events), 1, "{early}");
        assert!(rise > 200.0, "{early}: {rise}");
    }
    // On her way down she is out of it.
    let mut world = about_to_slam(Character::Nico, 50.0);
    place(&mut world, 10.0 * TILE + 50.0, FLOOR - 60.0);
    let lola = &mut world.partner.as_mut().unwrap().hero;
    lola.on_ground = false;
    step(&mut world, SLAM);
    let events = steps(&mut world, NOTHING, 30);
    assert_eq!(launches(&events), 0);
}

#[test]
fn no_launch_through_a_wall_or_a_broken_floor_nor_on_coming_back() {
    let slam = |t| if t == 0 { SLAM } else { NOTHING };
    let on = |map: &str, gap: f32| {
        let level = Arc::new(Level::parse(map).unwrap());
        let mut world = World::enter(level, Party::both(Character::Nico), Carry::default());
        step(&mut world, WAIT);
        world.player = about_to_slam(Character::Nico, 0.0).player;
        place(&mut world, 10.0 * TILE + gap, FLOOR);
        world
    };
    assert_eq!(launches(&lola_rises(&mut on(FLAT, 60.0), slam).1), 1);
    for wall in ["#", "H"] {
        // Column 11, between them.
        let map = FLAT.replace("....P......", &format!("....P......{wall}")[..]);
        let map = map.replace(
            &format!("{wall}................................................."),
            &format!("{wall}................................................"),
        );
        let mut world = on(&map, 60.0);
        world.player.body.x -= 6.0;
        assert_eq!(launches(&lola_rises(&mut world, slam).1), 0, "{wall}");
    }
    let broken = FLAT.replace("############", "#########XXX") + "\n" + &"#".repeat(60);
    let mut world = on(&broken, 50.0);
    step(&mut world, SLAM);
    let mut events = Vec::new();
    while world.blocks_broken() == 0 {
        events = step(&mut world, NOTHING);
    }
    assert_eq!(launches(&events), 0, "he went on through");

    let mut world = about_to_slam(Character::Nico, 50.0);
    world.partner.as_mut().unwrap().away = true;
    let events = lola_rises(&mut world, slam).1;
    assert!(joined(&events));
    assert_eq!(launches(&events), 0);
}

#[test]
fn a_run_with_a_launch_replays() {
    let level = Arc::new(Level::parse(FLAT).unwrap());
    let party = Party::both(Character::Nico);
    let mut run = Recording::new(level, party, Carry::default());
    let mut t = 0;
    let world = run.record(300, |_| {
        t += 1;
        Some(Input {
            right: t < 60,
            jump: (100..130).contains(&t),
            jump_pressed: t == 100,
            slam_pressed: t == 130,
            switch_pressed: t == 150,
            ..NOTHING
        })
    });
    let mut launched = 0;
    run.replay(|_, events| launched += launches(events));
    assert_eq!(launched, 1);
    assert_eq!(run.hashes().last(), Some(&world.state_hash()));
}
