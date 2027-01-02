//! One play session in a level: the player, enemies, pickups, score, lives
//! and the rules that tie them together.

use std::sync::Arc;

use super::boss::{Boss, BossState};
use super::character::Character;
use super::dice::RUNNING_BY;
use super::enemy::{Enemy, EnemyState};
use super::familiar::Familiar;
use super::fate::{way_of, Fate, CLEARANCE};
use super::habits::{hops, plans, Habits, Seen, Tally};
use super::level::{Cell, EnemySpawn, Gate, Level, Tile, TILE};
use super::nemesis::Foe;
use super::party::{
    Partner, Party, LAUNCH_GRACE, LAUNCH_REACH, LAUNCH_REACH_Y, TETHER_X, TETHER_Y,
};
use super::physics::{tile_coord, Aabb, Vec2};
use super::platform::Platform;
use super::player::{under_feet, DeathCause, Player, INVULN_TICKS};
use super::temper::{wants, Scene, Temper, THINK_TICKS};
use super::{Input, TICK};
use crate::events::GameEvent;

/// Lives at the start of a run.
pub const START_LIVES: u32 = 3;
/// Hearts per life: a hit with more than one left costs a heart, a hit on the
/// last one costs the life.
pub const MAX_HEARTS: u32 = 2;
/// The level timer, in seconds, unless the level's rules say otherwise.
/// Refilled on every respawn.
pub const TIME_LIMIT_SECS: u32 = 300;
const TICKS_PER_SEC: u32 = 120;
/// Points per coin.
pub const COIN_SCORE: u32 = 50;
/// Points for the first stomp before landing; each further stomp in the same
/// chain doubles, up to [`STOMP_SCORE_MAX`].
pub const STOMP_SCORE: u32 = 100;
pub const STOMP_SCORE_MAX: u32 = 6400;
/// Points for an enemy the cat defeats: flat, and outside the stomp chain.
pub const CAT_SCORE: u32 = 100;
/// Points for beating a boss.
pub const BOSS_SCORE: u32 = 5000;
/// Points per whole second left on the timer at the goal.
pub const TIME_BONUS_PER_SEC: u32 = 10;

/// Coin pickup box size (centred on the coin).
pub const COIN_SIZE: f32 = 20.0;
/// Checkpoint flag: touch box width and height (above its base).
pub const CHECKPOINT_W: f32 = 16.0;
pub const CHECKPOINT_H: f32 = 2.0 * TILE;
/// Goal flagpole: touch box width and height (above its base).
pub const GOAL_W: f32 = 16.0;
pub const GOAL_H: f32 = 4.0 * TILE;

/// A coin in the level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coin {
    center: Vec2,
    collected: bool,
}

impl Coin {
    /// Centre, in pixels.
    pub fn center(&self) -> Vec2 {
        self.center
    }

    /// Picked up already: do not draw it. Coins stay collected after a death.
    pub fn collected(&self) -> bool {
        self.collected
    }

    pub fn aabb(&self) -> Aabb {
        Aabb::new(
            self.center.x - COIN_SIZE * 0.5,
            self.center.y - COIN_SIZE * 0.5,
            COIN_SIZE,
            COIN_SIZE,
        )
    }
}

/// A checkpoint flag. Touching it activates it and makes it the respawn point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Checkpoint {
    base: Vec2,
    activated: bool,
}

impl Checkpoint {
    /// Bottom-centre of the pole, on the ground, in pixels.
    pub fn base(&self) -> Vec2 {
        self.base
    }

    pub fn activated(&self) -> bool {
        self.activated
    }

    pub fn aabb(&self) -> Aabb {
        Aabb::new(
            self.base.x - CHECKPOINT_W * 0.5,
            self.base.y - CHECKPOINT_H,
            CHECKPOINT_W,
            CHECKPOINT_H,
        )
    }
}

/// The goal flagpole. Touching it completes the level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goal {
    base: Vec2,
}

impl Goal {
    /// Bottom-centre of the pole, on the ground, in pixels.
    pub fn base(&self) -> Vec2 {
        self.base
    }

    pub fn aabb(&self) -> Aabb {
        Aabb::new(
            self.base.x - GOAL_W * 0.5,
            self.base.y - GOAL_H,
            GOAL_W,
            GOAL_H,
        )
    }
}

/// Which way out of the level was taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Exit {
    Goal,
    Secret,
}

/// What a player brings into a level, and takes out of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Carry {
    pub lives: u32,
    pub score: u32,
    pub coins: u32,
}

impl Default for Carry {
    fn default() -> Self {
        Self {
            lives: START_LIVES,
            score: 0,
            coins: 0,
        }
    }
}

/// Whether the session is still going.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorldStatus {
    Playing,
    /// The goal was reached.
    Complete,
    /// The last life was lost (after the death sequence).
    GameOver,
}

/// One play session in one level.
#[derive(Clone, Debug, PartialEq)]
pub struct World {
    /// Shared by every clone until one of them breaks a block or moves a gate.
    level: Arc<Level>,
    /// The cracked blocks gone from `level` in this life, in the order they broke.
    broken: Vec<Cell>,
    /// The gates of `level` are open.
    gates_open: bool,
    /// The hero who is played.
    pub(crate) player: Player,
    /// The other one, when both came.
    pub(crate) partner: Option<Partner>,
    pub(crate) enemies: Vec<Enemy>,
    pub(crate) boss: Option<Boss>,
    /// Lola's cat.
    pub(super) familiar: Option<Familiar>,
    coins: Vec<Coin>,
    checkpoints: Vec<Checkpoint>,
    goal: Option<Goal>,
    secret: Option<Goal>,
    pub(super) exit: Option<Exit>,
    respawn: Vec2,
    pub(super) score: u32,
    pub(super) coin_count: u32,
    pub(crate) lives: u32,
    pub(crate) hearts: u32,
    pub(crate) time_left_ticks: u32,
    tick: u64,
    /// Ticks played since the hero last started: where the platforms are.
    platform_clock: u32,
    pub(crate) stomp_chain: u32,
    pub(super) status: WorldStatus,
    time_bonus: u32,
    pub(crate) fate: Fate,
    /// What took the last life.
    fell_to: Option<Foe>,
    /// What took the last heart, or life.
    hit_by: Option<Foe>,
    /// This life under attack.
    life: Tally,
    /// What opponents know of the party. Nothing where they do not learn.
    pub(super) habits: Habits,
}

/// Where opponents learn, each has a temper, the same for the same `seed`.
fn spawn_enemies(level: &Level, seed: u64) -> Vec<Enemy> {
    let spawn = |(i, s): (usize, &EnemySpawn)| {
        let id = i as u32;
        let temper = Temper::of(s.kind, id, seed).filter(|_| level.rules().adaptive);
        Enemy::spawn(id, s.kind, s.cell).with_temper(temper)
    };
    level.enemy_spawns().iter().enumerate().map(spawn).collect()
}

/// Lola, played or not.
fn lola<'a>(player: &'a Player, partner: &'a Option<Partner>) -> Option<&'a Player> {
    std::iter::once(player)
        .chain(partner.as_ref().map(|p| &p.hero))
        .find(|hero| hero.character() == Character::Lola)
}

/// What was pushed since `from` is the second player's.
fn mark_second(events: &mut Vec<GameEvent>, from: usize) {
    if events.len() > from {
        events.insert(from, GameEvent::SecondPlayer(true));
        events.push(GameEvent::SecondPlayer(false));
    }
}

/// The hurting part of a spike tile: its lower half, a little narrower.
fn spike_box(cell: Cell) -> Aabb {
    Aabb::new(
        cell.x as f32 * TILE + 4.0,
        cell.y as f32 * TILE + TILE * 0.5,
        TILE - 8.0,
        TILE * 0.5,
    )
}

/// Opponents see a hero this far, px: about half the screen.
const SIGHT: f32 = 13.0 * TILE;
/// Closer than this to an opponent is near, px.
const CLOSE: f32 = 5.0 * TILE;

/// Nobody is switched to with an enemy closer than this, px.
const SWITCH_MARGIN: f32 = 24.0;

impl World {
    /// A fresh session at the level's start: full lives and hearts, no
    /// score, every coin and enemy in place.
    pub fn new(level: Level) -> World {
        World::with_character(level, Character::default())
    }

    /// Like [`World::new`], playing as `character` (kept through respawns).
    pub fn with_character(level: Level, character: Character) -> World {
        World::enter(Arc::new(level), character, Carry::default())
    }

    /// Enters `level` as `party` (or one character alone), with what they bring
    /// from the last one.
    pub fn enter(level: Arc<Level>, party: impl Into<Party>, carry: Carry) -> World {
        let party = party.into();
        let respawn = level.player_start().floor();
        let player = Player::spawn_as(respawn, party.lead);
        let partner = party
            .both
            .then(|| Partner::join(party.lead.other(), party.two_players, &player));
        World {
            familiar: lola(&player, &partner).map(|lola| Familiar::beside(lola, &level)),
            gates_open: false,
            player,
            partner,
            enemies: spawn_enemies(&level, 0),
            boss: level.boss_spawn().map(|s| Boss::spawn(s, &level)),
            coins: level
                .coin_cells()
                .iter()
                .map(|c| Coin {
                    center: c.center(),
                    collected: false,
                })
                .collect(),
            checkpoints: level
                .checkpoint_cells()
                .iter()
                .map(|c| Checkpoint {
                    base: c.floor(),
                    activated: false,
                })
                .collect(),
            goal: level.goal_cell().map(|c| Goal { base: c.floor() }),
            secret: level.secret_cell().map(|c| Goal { base: c.floor() }),
            exit: None,
            respawn,
            score: carry.score,
            coin_count: carry.coins,
            lives: carry.lives,
            hearts: MAX_HEARTS,
            time_left_ticks: level.rules().time_secs * TICKS_PER_SEC,
            tick: 0,
            platform_clock: 0,
            stomp_chain: 0,
            status: WorldStatus::Playing,
            time_bonus: 0,
            broken: Vec::new(),
            fate: Fate::new(&level, 0),
            fell_to: None,
            hit_by: None,
            life: Tally::default(),
            habits: Habits::UNKNOWN,
            level,
        }
    }

    /// The same start with the chance of `seed`; 0 until then.
    pub fn with_seed(mut self, seed: u64) -> World {
        self.fate = Fate::new(&self.level, seed);
        self.enemies = spawn_enemies(&self.level, seed);
        self
    }

    /// The same start against opponents who know the party already.
    pub fn with_habits(mut self, habits: Habits) -> World {
        self.habits = habits;
        self
    }

    /// What took the last life, if one was lost here.
    pub fn fell_to(&self) -> Option<Foe> {
        self.fell_to
    }

    /// What took the last heart or life, if one was lost here.
    pub fn hit_by(&self) -> Option<Foe> {
        self.hit_by
    }

    /// This life under attack, or the one just lost.
    pub(crate) fn life(&self) -> Tally {
        self.life
    }

    /// What opponents think of the party.
    pub fn habits(&self) -> &Habits {
        &self.habits
    }

    /// What chance decided so far.
    pub fn fate(&self) -> &Fate {
        &self.fate
    }

    /// The tile map. Its `width_px()`/`height_px()` bound the camera.
    pub fn level(&self) -> &Level {
        &self.level
    }

    pub fn player(&self) -> &Player {
        &self.player
    }

    /// The other hero: the second player's, or nobody's. `None` alone, and while
    /// they are out of the level.
    pub fn partner(&self) -> Option<&Player> {
        let partner = self.partner.as_ref().filter(|p| !p.away);
        partner.map(|p| &p.hero)
    }

    /// The heroes somebody plays, the first player's first.
    pub fn played(&self) -> impl Iterator<Item = &Player> {
        let second = self.partner().filter(|_| self.has_two_players());
        std::iter::once(&self.player).chain(second)
    }

    /// A second player plays the other hero.
    pub fn has_two_players(&self) -> bool {
        self.partner.as_ref().is_some_and(|p| p.played)
    }

    /// The partner was told to stay put.
    pub fn partner_waits(&self) -> bool {
        self.partner.as_ref().is_some_and(|p| p.wait)
    }

    /// Live enemies, including squashed ones still on screen.
    pub fn enemies(&self) -> &[Enemy] {
        &self.enemies
    }

    /// The level's boss, also while it is going down; `None` once it is gone.
    pub fn boss(&self) -> Option<&Boss> {
        self.boss.as_ref()
    }

    /// The goal can be taken: there is no boss left to beat.
    pub fn goal_is_open(&self) -> bool {
        self.boss.as_ref().is_none_or(Boss::is_defeated)
    }

    /// The secret exit, if the level has one.
    pub fn secret_exit(&self) -> Option<&Goal> {
        self.secret.as_ref()
    }

    /// How the level was left; `None` until it is complete.
    pub fn exit(&self) -> Option<Exit> {
        self.exit
    }

    /// What the player takes to the next level.
    pub fn carry(&self) -> Carry {
        Carry {
            lives: self.lives,
            score: self.score,
            coins: self.coin_count,
        }
    }

    /// Lola's cat; `None` for a character without one.
    pub fn familiar(&self) -> Option<&Familiar> {
        self.familiar.as_ref()
    }

    /// Every coin of the level, collected or not.
    pub fn coins(&self) -> &[Coin] {
        &self.coins
    }

    pub fn checkpoints(&self) -> &[Checkpoint] {
        &self.checkpoints
    }

    /// The goal (always present in a validated level).
    pub fn goal(&self) -> Option<&Goal> {
        self.goal.as_ref()
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    /// Coins picked up this run.
    pub fn coin_count(&self) -> u32 {
        self.coin_count
    }

    /// Lives left, including the one being played.
    pub fn lives(&self) -> u32 {
        self.lives
    }

    /// Hearts left in this life (0 while dead).
    pub fn hearts(&self) -> u32 {
        self.hearts
    }

    pub fn max_hearts(&self) -> u32 {
        MAX_HEARTS
    }

    /// Time left on the level timer, in seconds.
    pub fn time_left(&self) -> f32 {
        self.time_left_ticks as f32 * TICK
    }

    /// Time left rounded up to whole seconds, for the HUD.
    pub fn time_left_secs(&self) -> u32 {
        self.time_left_ticks.div_ceil(TICKS_PER_SEC)
    }

    /// Steps simulated in this session. Monotonic: use it for animation.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// The moving platforms, and the top-left corner of each now, in pixels.
    pub fn platforms(&self) -> impl Iterator<Item = (&Platform, Vec2)> {
        let at = self.platform_clock;
        self.level
            .platforms()
            .iter()
            .map(move |p| (p, p.position(at)))
    }

    /// How many cracked blocks are broken.
    pub fn blocks_broken(&self) -> usize {
        self.broken.len()
    }

    pub fn gates_open(&self) -> bool {
        self.gates_open
    }

    pub fn status(&self) -> WorldStatus {
        self.status
    }

    /// Points awarded for time left when the goal was reached (0 before).
    pub fn time_bonus(&self) -> u32 {
        self.time_bonus
    }

    /// A hash of everything that decides how the run goes on: two worlds of
    /// the same level with the same hash play the same. For tests and replays,
    /// not for every frame: it prints the whole state.
    pub fn state_hash(&self) -> u64 {
        use std::fmt::Write;
        // Every field by name: a new one does not compile until it is here.
        let World {
            // What a step changes in it is in `broken`, `gates_open` and `fate`.
            level: _,
            broken,
            gates_open,
            player,
            partner,
            enemies,
            boss,
            familiar,
            coins,
            checkpoints,
            goal,
            secret,
            exit,
            respawn,
            score,
            coin_count,
            lives,
            hearts,
            time_left_ticks,
            tick,
            platform_clock,
            stomp_chain,
            status,
            time_bonus,
            fate,
            fell_to,
            hit_by,
            life,
            habits,
        } = self;
        let mut hasher = super::replay::Hasher::new();
        let actors = (player, partner, enemies, boss, familiar);
        let places = (
            broken,
            gates_open,
            coins,
            checkpoints,
            goal,
            secret,
            exit,
            respawn,
        );
        let counts = (score, coin_count, lives, hearts, stomp_chain, time_bonus);
        let clocks = (time_left_ticks, tick, platform_clock, status);
        write!(
            hasher,
            "{actors:?}{places:?}{counts:?}{clocks:?}{fate:?}{fell_to:?}{hit_by:?}{life:?}{habits:?}"
        )
        .expect("a hasher takes everything");
        hasher.finish()
    }

    /// Where the player comes back after losing a life (feet, in pixels).
    pub fn respawn_point(&self) -> Vec2 {
        self.respawn
    }

    /// One [`TICK`] of play. Does nothing once the session is over.
    pub(crate) fn step(&mut self, input: &Input, events: &mut Vec<GameEvent>) {
        if self.status != WorldStatus::Playing {
            return;
        }
        self.tick += 1;

        if self.player.is_dead() {
            // The world holds still during the death sequence.
            self.player
                .update(&self.level, self.platform_clock, input, events);
            if let Some(partner) = self.partner.as_mut().filter(|p| p.played) {
                partner
                    .hero
                    .update(&self.level, self.platform_clock, input, events);
            }
            if self.player.death_finished() {
                if self.lives == 0 {
                    self.status = WorldStatus::GameOver;
                    events.push(GameEvent::GameOver);
                } else {
                    self.respawn();
                }
            }
            return;
        }

        self.time_left_ticks = self.time_left_ticks.saturating_sub(1);
        if self.time_left_ticks == 0 {
            self.kill(Foe::Time, events);
            return;
        }
        let heroes = self.whereabouts();

        self.command_party(input, events);
        self.player
            .update(&self.level, self.platform_clock, input, events);
        let came_back = self.move_partner(input, events);
        self.platform_clock += 1;
        self.break_blocks(events);
        // Nobody is thrown up on the tick they appear.
        if !came_back {
            self.launch_lola(events);
        }
        self.move_gates(events);
        self.play_with_fate(input, events);

        // Everyone goes for the nearest hero who can be hurt.
        let first = self.player.center();
        let second = self.partner.as_ref().filter(|p| p.played);
        let second = second.map(|p| p.hero.center());
        let nearest = |from: Vec2| {
            let far = |to: Vec2| {
                let (dx, dy) = (to.x - from.x, to.y - from.y);
                dx * dx + dy * dy
            };
            second.filter(|s| far(*s) < far(first)).unwrap_or(first)
        };
        let level = &self.level;
        self.enemies
            .retain_mut(|e| e.update(level, nearest(e.aabb().center())));
        let boss_was = self.boss.as_ref().map(Boss::state);
        if let Some(boss) = self.boss.as_ref() {
            // Of two heroes, one it can reach.
            let (left, right) = boss.arena();
            let inside = |at: &Vec2| (left..right).contains(&at.x);
            let target = match second {
                Some(second) if inside(&first) != inside(&second) => {
                    if inside(&first) {
                        first
                    } else {
                        second
                    }
                }
                _ => nearest(boss.aabb().center()),
            };
            self.update_boss(target, events);
        }
        if self.level.rules().adaptive {
            self.choose_moves(boss_was, heroes);
        }

        self.update_familiar(input, events);
        self.touch(input, events);
        // What ended the life, or the level, for one ended it for both.
        let goes_on = self.status == WorldStatus::Playing && !self.player.is_dead();
        if goes_on && self.has_two_players() {
            // The second player's hero takes the first one's place meanwhile.
            let from = events.len();
            self.swap_heroes();
            self.touch(&input.second.into(), events);
            self.swap_heroes();
            mark_second(events, from);
        }
        if self.level.rules().adaptive {
            self.note_habits();
        }
    }

    /// The centre of each hero who is played, and the way they walk (-1, 0 or 1).
    fn whereabouts(&self) -> [Option<(Vec2, f32)>; 2] {
        let now = |hero: &Player| {
            let vx = hero.velocity().x;
            let walks = if vx.abs() < 1.0 { 0.0 } else { vx.signum() };
            (hero.center(), walks)
        };
        let second = self.partner.as_ref().filter(|p| p.played);
        [Some(now(&self.player)), second.map(|p| now(&p.hero))]
    }

    /// Opponents who start an attack on this step decide how to go about it, from what
    /// they saw before it.
    fn choose_moves(&mut self, boss_was: Option<BossState>, heroes: [Option<(Vec2, f32)>; 2]) {
        let stream = &mut self.fate.streams.enemy;
        for enemy in self.enemies.iter_mut().filter(|e| e.is_choosing()) {
            enemy.hop = hops(enemy.id(), &self.habits).draw(stream);
        }
        for enemy in &mut self.enemies {
            let Some(temper) = enemy.temper() else {
                continue;
            };
            // Not all at once.
            let now = (self.tick + u64::from(enemy.id()) * 13).is_multiple_of(THINK_TICKS);
            if !now || enemy.state() != EnemyState::Walking || !enemy.on_ground() {
                continue;
            }
            let at = enemy.aabb().center();
            let far = |hero: &(Vec2, f32)| {
                let (dx, dy) = (hero.0.x - at.x, hero.0.y - at.y);
                dx * dx + dy * dy
            };
            let nearest = heroes
                .iter()
                .flatten()
                .min_by(|a, b| far(a).total_cmp(&far(b)));
            let &(hero, hero_walks) = nearest.expect("there is a hero");
            let scene = Scene {
                level: &self.level,
                hero,
                hero_walks,
                coins: &self.coins,
            };
            let (side, pace) = wants(temper, at, enemy.home().x, &scene, stream);
            enemy.pace = pace;
            enemy.turn(side, &self.level);
        }
        if let (Some(boss), Some(before)) = (self.boss.as_mut(), boss_was) {
            if boss.is_choosing(before) {
                boss.set_plan(plans(boss.kind(), &self.habits).draw(stream));
            }
        }
    }

    /// Opponents who attack see how the heroes near them take it. Of a hop only the way down
    /// counts: on the way up, a player who will jump has not yet.
    pub(super) fn note_habits(&mut self) {
        let hops = |e: &&Enemy| e.is_landing();
        let rushes = |b: &&Boss| matches!(b.state(), BossState::Attacking { .. });
        let attackers = self.enemies.iter().filter(hops).map(Enemy::aabb);
        let attackers = attackers.chain(self.boss.iter().filter(rushes).map(Boss::aabb));
        let under_attack = self.seen_by(attackers);
        let ready = self.boss.iter().filter(|b| b.is_ready()).map(Boss::aabb);
        let ready = self.seen_by(ready);
        self.habits.note(&under_attack);
        self.habits.note_ready(&ready);
        self.life.count(&under_attack, &ready);
    }

    /// The heroes played within sight of `opponents`, but for who is thrown back by a hit:
    /// that is not their doing.
    fn seen_by(&self, opponents: impl Iterator<Item = Aabb> + Clone) -> Vec<Seen> {
        let second = self.partner.as_ref().filter(|p| p.played);
        let seen = |hero: &Player| {
            let at = hero.center();
            let within = |reach: f32| {
                opponents.clone().any(|body| {
                    let (x, y) = (body.center_x() - at.x, body.center().y - at.y);
                    x * x + y * y <= reach * reach
                })
            };
            (!hero.is_dead() && !hero.is_stunned() && within(SIGHT)).then(|| Seen {
                air: !hero.on_ground(),
                dash: hero.is_dashing() || hero.dash_cooldown > 0,
                dashes: hero.character() == Character::Lola,
                near: within(CLOSE),
            })
        };
        let heroes = std::iter::once(&self.player).chain(second.map(|p| &p.hero));
        heroes.filter_map(seen).collect()
    }

    fn swap_heroes(&mut self) {
        if let Some(partner) = self.partner.as_mut() {
            std::mem::swap(&mut self.player, &mut partner.hero);
            std::mem::swap(&mut self.stomp_chain, &mut partner.stomp_chain);
        }
    }

    /// What `player` meets where the step took them.
    fn touch(&mut self, input: &Input, events: &mut Vec<GameEvent>) {
        if self.player.on_ground() {
            self.stomp_chain = 0;
        }
        self.touch_bets(events);
        self.collect_coins(events);
        self.touch_checkpoints(events);
        if self.touch_goal(events) {
            return;
        }
        self.touch_spikes(events);
        self.touch_enemies(input, events);
        self.touch_boss(input, events);
        if self.player.aabb().top() > self.level.height_px() {
            self.fall(events);
        }
    }

    /// Switch and wait, before anyone moves.
    pub(crate) fn command_party(&mut self, input: &Input, events: &mut Vec<GameEvent>) {
        let can_switch = input.switch_pressed && self.can_switch();
        let Some(partner) = self.partner.as_mut().filter(|p| !p.played) else {
            return;
        };
        if input.wait_pressed {
            partner.wait = !partner.wait;
        }
        if can_switch {
            std::mem::swap(&mut self.player, &mut partner.hero);
            partner.lost = 0;
            // What protects the one protects the other: a switch is no way
            // into a second hit, nor out of the first.
            self.player.invuln = partner.hero.invuln;
            partner.hero.invuln = 0;
            // Whoever is in a jump goes on with it.
            for hero in [&mut self.player, &mut partner.hero] {
                hero.jump_kept = hero.jump_rising;
            }
            let Vec2 { x, y } = self.player.center();
            events.push(GameEvent::HeroSwitched { x, y });
        }
    }

    /// A switch neither costs anything by itself nor gets anyone out of a
    /// fall: neither hero is about to land in a pit or on spikes, and nothing
    /// harmful is upon the one to be played.
    pub fn can_switch(&self) -> bool {
        let Some(hero) = self.partner() else {
            return false;
        };
        if self.has_two_players() || self.player.is_dead() || self.player.is_stunned() {
            return false;
        }
        let body = hero.aabb();
        // Where they are by the time the player can act.
        let (dx, dy) = (hero.velocity().x * TICK, hero.velocity().y * TICK);
        let soon = Aabb::new(body.x + dx, body.y + dy, body.w, body.h);
        let wide = Aabb::new(
            body.x - SWITCH_MARGIN,
            body.y - SWITCH_MARGIN,
            body.w + 2.0 * SWITCH_MARGIN,
            body.h + 2.0 * SWITCH_MARGIN,
        );
        let enemy = |e: &Enemy| e.is_harmful() && wide.overlaps(&e.aabb());
        let boss = |b: &Boss| b.harm_box().is_some_and(|harm| wide.overlaps(&harm));
        self.lands_safely(&self.player)
            && self.lands_safely(hero)
            && self.spikes_at(body).is_none()
            && self.spikes_at(soon).is_none()
            && !self.enemies.iter().any(enemy)
            && !self.boss.as_ref().is_some_and(boss)
    }

    /// `hero` stands, or has a floor below and no spikes on it.
    fn lands_safely(&self, hero: &Player) -> bool {
        let body = hero.aabb();
        let over_platform = || {
            self.platforms().any(|(p, at)| {
                at.y >= body.bottom() - 1.0
                    && body.left() < at.x + p.width() as f32 * TILE
                    && body.right() > at.x
            })
        };
        if hero.on_ground() || over_platform() {
            return true;
        }
        let (c0, c1) = body.tile_cols();
        let top = tile_coord(body.bottom() - 1.0).max(0);
        let mut floor = false;
        for col in c0..=c1 {
            let first = (top..self.level.height()).find(|row| {
                self.level.supports(col, *row) || self.level.tile(col, *row) == Tile::Spikes
            });
            match first {
                Some(row) if self.level.tile(col, row) == Tile::Spikes => return false,
                Some(_) => floor = true,
                None => {}
            }
        }
        floor
    }

    /// The other hero's step. What a helper does is neither heard nor counted.
    /// Whether they came back beside the first one.
    fn move_partner(&mut self, input: &Input, events: &mut Vec<GameEvent>) -> bool {
        let Some(partner) = self.partner.as_mut() else {
            return false;
        };
        if partner.played {
            let input = input.second.into();
            let from = events.len();
            partner
                .hero
                .update(&self.level, self.platform_clock, &input, events);
            mark_second(events, from);
        } else if !partner.away {
            partner.step(&self.player, &self.level, self.platform_clock);
        }
        let comes_back = self.partner_comes_back() && self.player.on_ground();
        if comes_back {
            self.rejoin(events);
        }
        comes_back
    }

    fn partner_comes_back(&self) -> bool {
        let Some(partner) = self.partner.as_ref() else {
            return false;
        };
        if !partner.played {
            return partner.is_lost();
        }
        let (one, two) = (self.player.feet(), partner.hero.feet());
        let apart = (one.x - two.x).abs() > TETHER_X || (one.y - two.y).abs() > TETHER_Y;
        // In the air, they may be falling out: no way round what that costs. And while
        // somebody holds a gate for the other, the distance is what it is for.
        apart
            && partner.hero.on_ground()
            && !self.heroes().any(|hero| self.plate_under(hero).is_some())
    }

    /// The other hero, back exactly where the played one stands.
    fn rejoin(&mut self, events: &mut Vec<GameEvent>) {
        let Some(partner) = self.partner.as_mut() else {
            return;
        };
        let character = partner.hero.character();
        if partner.played {
            partner.hero.end_dash(events);
        }
        // Coming back is no way out of what a hit costs, nor into another.
        let invuln = partner.hero.invuln;
        *partner = Partner::join(character, partner.played, &self.player);
        partner.hero.invuln = invuln;
        let Vec2 { x, y } = partner.hero.center();
        events.push(GameEvent::HelperJoined { x, y });
        if character == Character::Lola {
            self.familiar = Some(Familiar::beside(&partner.hero, &self.level));
        }
    }

    /// Breaks the cracked blocks a slam came down on.
    fn break_blocks(&mut self, events: &mut Vec<GameEvent>) {
        // A slam goes on after a switch.
        let heroes = std::iter::once(&self.player).chain(self.partner.as_ref().map(|p| &p.hero));
        let cells: Vec<Cell> = heroes
            .filter_map(|hero| hero.slam_hit)
            .flat_map(under_feet)
            .collect();
        for cell in cells {
            if self.level.tile(cell.x, cell.y) == Tile::Cracked {
                Arc::make_mut(&mut self.level).break_block(cell);
                self.broken.push(cell);
                let Vec2 { x, y } = cell.center();
                events.push(GameEvent::BlockBroken { x, y });
            }
        }
    }

    /// Nico's slam throws up Lola standing beside him, whoever is played.
    fn launch_lola(&mut self, events: &mut Vec<GameEvent>) {
        let Some(partner) = self.partner.as_mut() else {
            return;
        };
        let (nico, lola) = match self.player.character() {
            Character::Nico => (&self.player, &mut partner.hero),
            Character::Lola => (&partner.hero, &mut self.player),
        };
        // Still slamming, he went through what he hit.
        if nico.slam_hit.is_none() || nico.slamming {
            return;
        }
        let (from, to) = (nico.feet(), lola.feet());
        let up = from.y - to.y;
        let level_with_him = up.abs() <= LAUNCH_REACH_Y;
        // A jump pressed a little too early is taken over, as at a spring.
        let just_jumped = lola.velocity().y < 0.0 && (0.0..=LAUNCH_GRACE).contains(&up);
        let row = tile_coord(from.y - 1.0);
        let (left, right) = (tile_coord(from.x.min(to.x)), tile_coord(from.x.max(to.x)));
        if (level_with_him || just_jumped)
            && (from.x - to.x).abs() <= LAUNCH_REACH
            && !(left..=right).any(|col| self.level.is_solid(col, row))
        {
            lola.launch(events);
        }
    }

    /// Nico's weight on a plate opens the gates. They wait to close until nobody is
    /// in one, and close together: nobody is shut in between two cells of a wide one.
    fn move_gates(&mut self, events: &mut Vec<GameEvent>) {
        if self.level.gates().is_empty() {
            return;
        }
        let pressed = self.heroes().any(|hero| self.plate_under(hero).is_some());
        let held = || {
            self.level.gates().iter().map(Gate::aabb).any(|gate| {
                self.heroes().any(|hero| gate.overlaps(&hero.aabb()))
                    || self.enemies.iter().any(|e| gate.overlaps(&e.aabb()))
            })
        };
        let open = pressed || self.gates_open && held();
        if open != self.gates_open {
            self.set_gates(open);
            for gate in self.level.gates() {
                let Vec2 { x, y } = gate.aabb().center();
                events.push(GameEvent::GateMoved { x, y, open });
            }
        }
    }

    /// Anchors, shakes and looks, in that order: what was just seen is not drawn again.
    pub(super) fn play_with_fate(&mut self, input: &Input, events: &mut Vec<GameEvent>) {
        if self.level.zones().is_empty() {
            return;
        }
        // Still slamming, he went through what he hit.
        let lands = |hero: &&Player| hero.slam_hit.is_some() && !hero.slamming;
        let nico = self.heroes().find(lands).cloned();
        if let Some(nico) = nico {
            self.fate.anchor(&self.level, &nico, events);
        }
        if input.shake_pressed {
            if self.can_shake() {
                self.coin_count -= self.fate.price();
                self.fate.shake(&mut self.level, events);
            } else {
                events.push(GameEvent::ShakeRefused);
            }
        }
        let bodies = self.bodies(|hero| hero.aabb().grown(CLEARANCE));
        let partner = self.partner.as_ref().filter(|p| !p.away);
        let heroes = std::iter::once(&self.player).chain(partner.map(|p| &p.hero));
        let bodies = bodies.iter().copied();
        self.fate.look(&mut self.level, heroes, bodies, events);
    }

    /// A shake now would be paid for and would draw zones again.
    pub fn can_shake(&self) -> bool {
        let bodies = self.bodies(|hero| way_of(hero).grown(2.0));
        let bodies = bodies.iter().copied();
        self.fate.can_shake(&self.level, self.coin_count, bodies)
    }

    /// The room everybody takes up: that of a hero somebody plays is for `played` to say.
    /// Nobody steers the helper, so it cannot be surprised. Standing on a zone counts.
    fn bodies(&self, played: impl Fn(&Player) -> Aabb) -> Vec<Aabb> {
        let partner = self.partner.as_ref().filter(|p| !p.away);
        let helper = |p: &Partner| match p.played {
            true => played(&p.hero),
            false => p.hero.aabb().grown(2.0),
        };
        let cat = self.familiar.iter().filter(|cat| !cat.is_gone());
        std::iter::once(played(&self.player))
            .chain(partner.map(helper))
            .chain(self.enemies.iter().map(Enemy::aabb))
            .chain(self.boss.iter().map(Boss::aabb))
            .chain(cat.map(Familiar::aabb))
            .collect()
    }

    fn set_gates(&mut self, open: bool) {
        if open != self.gates_open {
            self.gates_open = open;
            Arc::make_mut(&mut self.level).set_gates(open);
        }
    }

    /// Every hero in the level, the played one first.
    fn heroes(&self) -> impl Iterator<Item = &Player> {
        let partner = self.partner.as_ref().filter(|p| !p.away);
        std::iter::once(&self.player).chain(partner.map(|p| &p.hero))
    }

    /// Somebody heavy enough stands on the plate at `cell`.
    pub fn is_pressed(&self, cell: Cell) -> bool {
        let on = |hero| self.plate_under(hero).is_some_and(|plate| plate == cell);
        self.heroes().any(on)
    }

    /// The plate Nico stands on, the first from the left: Lola is too light for one.
    pub fn plate_under(&self, hero: &Player) -> Option<Cell> {
        if hero.character() != Character::Nico || !hero.on_ground() || hero.is_dead() {
            return None;
        }
        let body = hero.aabb();
        let (c0, c1) = body.tile_cols();
        let row = tile_coord(body.bottom() - 1.0);
        (c0..=c1)
            .map(|col| Cell::new(col, row))
            .find(|c| self.level.tile(c.x, c.y) == Tile::Plate)
    }

    /// The bet whose block the head met; of two, the one more of it met.
    fn touch_bets(&mut self, events: &mut Vec<GameEvent>) {
        // Money is never staked by accident.
        if !self.player.bumped || self.player.velocity().x.abs() > RUNNING_BY {
            return;
        }
        let head = self.player.aabb();
        let row = tile_coord(head.top() - 1.0);
        let (left, right) = head.tile_cols();
        let mut bets = self.level.bet_cells().iter().enumerate();
        let bet = bets.find(|(_, cell)| cell.y == row && (left..=right).contains(&cell.x));
        if let Some((i, cell)) = bet {
            self.coin_count = self.fate.bet(i, self.coin_count, cell.center(), events);
        }
    }

    fn collect_coins(&mut self, events: &mut Vec<GameEvent>) {
        let body = self.player.aabb();
        for i in 0..self.coins.len() {
            if body.overlaps(&self.coins[i].aabb()) {
                self.take_coin(i, events);
            }
        }
    }

    /// Collects coin `i`, whoever reached it. Nothing if it is gone already.
    pub(super) fn take_coin(&mut self, i: usize, events: &mut Vec<GameEvent>) {
        let coin = &mut self.coins[i];
        if coin.collected {
            return;
        }
        coin.collected = true;
        self.coin_count = self.coin_count.saturating_add(1);
        self.score = self.score.saturating_add(COIN_SCORE);
        events.push(GameEvent::CoinCollected {
            x: coin.center.x,
            y: coin.center.y,
        });
    }

    /// Moves the cat and applies what it did.
    fn update_familiar(&mut self, input: &Input, events: &mut Vec<GameEvent>) {
        let second = self.has_two_players().then_some(input.second);
        let lola = lola(&self.player, &self.partner);
        let (Some(cat), Some(lola)) = (self.familiar.as_mut(), lola) else {
            return;
        };
        // Whoever plays Lola calls it.
        let called = if self.player.character() == Character::Lola {
            input.familiar_pressed
        } else {
            second.is_some_and(|pad| pad.familiar_pressed)
        };
        let deed = cat.update(
            &self.level,
            lola,
            &self.enemies,
            &self.coins,
            called,
            events,
        );
        if let Some(i) = deed.coin {
            self.take_coin(i, events);
        }
        let prey = deed
            .strike
            .and_then(|id| self.enemies.iter_mut().find(|e| e.id() == id));
        if let Some(enemy) = prey {
            enemy.squash();
            self.score = self.score.saturating_add(CAT_SCORE);
            let at = enemy.aabb();
            events.push(GameEvent::CatStruck {
                x: at.center_x(),
                y: at.top(),
            });
        }
    }

    fn touch_checkpoints(&mut self, events: &mut Vec<GameEvent>) {
        let body = self.player.aabb();
        for cp in &mut self.checkpoints {
            if !cp.activated && body.overlaps(&cp.aabb()) {
                cp.activated = true;
                self.respawn = cp.base;
                events.push(GameEvent::CheckpointReached {
                    x: cp.base.x,
                    y: cp.base.y,
                });
            }
        }
    }

    fn touch_goal(&mut self, events: &mut Vec<GameEvent>) -> bool {
        let body = self.player.aabb();
        let at = |goal: &Option<Goal>| goal.is_some_and(|g| body.overlaps(&g.aabb()));
        let exit = if at(&self.secret) {
            Exit::Secret
        } else if at(&self.goal) && self.goal_is_open() {
            Exit::Goal
        } else {
            return false;
        };
        self.exit = Some(exit);
        self.time_bonus = self.time_left_secs() * TIME_BONUS_PER_SEC;
        self.score = self.score.saturating_add(self.time_bonus);
        self.status = WorldStatus::Complete;
        events.push(GameEvent::LevelComplete);
        let lola = lola(&self.player, &self.partner);
        if let (Some(cat), Some(lola)) = (self.familiar.as_mut(), lola) {
            cat.celebrate(&self.level, lola, events);
        }
        true
    }

    fn touch_spikes(&mut self, events: &mut Vec<GameEvent>) {
        if self.player.is_dead() || self.player.is_invulnerable() {
            return;
        }
        if let Some(cell) = self.spikes_at(self.player.aabb()) {
            self.hurt(cell.center().x, Foe::Spikes, events);
        }
    }

    /// The spikes `body` touches.
    fn spikes_at(&self, body: Aabb) -> Option<Cell> {
        let (c0, c1) = body.tile_cols();
        let (r0, r1) = body.tile_rows();
        (r0..=r1)
            .flat_map(|ty| (c0..=c1).map(move |tx| Cell::new(tx, ty)))
            .find(|cell| {
                self.level.tile(cell.x, cell.y) == Tile::Spikes && body.overlaps(&spike_box(*cell))
            })
    }

    fn touch_enemies(&mut self, input: &Input, events: &mut Vec<GameEvent>) {
        if self.player.is_dead() {
            return;
        }
        let body = self.player.aabb();
        let descending = self.player.is_descending();
        let feet_before = self.player.prev_bottom;
        let mut stomped = false;
        let mut hurt_by = None;
        for enemy in &mut self.enemies {
            if !enemy.is_harmful() || !body.overlaps(&enemy.aabb()) {
                continue;
            }
            let before = enemy.prev_aabb();
            let above = descending && feet_before <= before.top() + before.h * 0.5;
            if above && enemy.kind().stompable() {
                enemy.squash();
                self.stomp_chain += 1;
                let points = (STOMP_SCORE << (self.stomp_chain - 1).min(6)).min(STOMP_SCORE_MAX);
                self.score = self.score.saturating_add(points);
                let at = enemy.aabb();
                events.push(GameEvent::EnemyStomped {
                    x: at.center_x(),
                    y: at.top(),
                });
                stomped = true;
            } else if hurt_by.is_none() {
                hurt_by = Some((enemy.aabb().center_x(), enemy.kind()));
            }
        }
        if stomped {
            self.player.bounce(input.jump);
        } else if let Some((x, kind)) = hurt_by {
            self.hurt(x, kind.into(), events);
        }
    }

    fn update_boss(&mut self, target: Vec2, events: &mut Vec<GameEvent>) {
        let Some(boss) = self.boss.as_mut() else {
            return;
        };
        if boss.update(target) {
            let c = boss.aabb().center();
            events.push(GameEvent::BossWoke { x: c.x, y: c.y });
        }
        if boss.state() == (BossState::Defeated { ticks: 0 }) {
            self.boss = None;
        }
    }

    fn touch_boss(&mut self, input: &Input, events: &mut Vec<GameEvent>) {
        let Some(boss) = self.boss.as_mut() else {
            return;
        };
        let body = self.player.aabb();
        if self.player.is_dead() || !body.overlaps(&boss.aabb()) {
            return;
        }
        let before = boss.prev_aabb();
        let above =
            self.player.is_descending() && self.player.prev_bottom <= before.top() + before.h * 0.5;
        if above && boss.can_be_stomped() {
            let c = boss.aabb().center();
            let (x, y) = (c.x, c.y);
            if boss.hit() {
                self.score = self.score.saturating_add(BOSS_SCORE);
                events.push(GameEvent::BossDefeated { x, y });
            } else {
                events.push(GameEvent::BossHit { x, y });
            }
            self.player.bounce(input.jump);
        } else if let Some(harm) = boss.harm_box().filter(|b| body.overlaps(b)) {
            let foe = boss.kind().into();
            self.hurt(harm.center_x(), foe, events);
        }
    }

    /// A hit from something at `source_x`: costs a heart, or the life on the
    /// last heart. Ignored while invulnerable.
    fn hurt(&mut self, source_x: f32, foe: Foe, events: &mut Vec<GameEvent>) {
        if self.player.is_dead() || self.player.is_invulnerable() {
            return;
        }
        if self.hearts > 1 {
            self.hearts -= 1;
            self.hit_by = Some(foe);
            self.player.end_dash(events);
            self.player.hurt(source_x);
            // The hearts are everybody's: what hit one spares the other meanwhile, or
            // two heroes side by side would lose a life to one touch.
            if let Some(partner) = self.partner.as_mut().filter(|p| p.played) {
                partner.hero.invuln = INVULN_TICKS;
            }
            events.push(GameEvent::PlayerHurt);
        } else {
            self.kill(foe, events);
        }
    }

    /// `player` fell out of the level. It costs the life, but between two players
    /// a heart only: the other one is still up there.
    fn fall(&mut self, events: &mut Vec<GameEvent>) {
        let other = self.partner.as_ref().filter(|p| p.played);
        let Some(other) = other.filter(|_| self.hearts > 1) else {
            self.kill(Foe::Pit, events);
            return;
        };
        let feet = Some(other.hero.stood).filter(|feet| self.is_footing(*feet));
        self.hearts -= 1;
        self.hit_by = Some(Foe::Pit);
        self.stomp_chain = 0;
        self.player.end_dash(events);
        self.player = Player::spawn_as(feet.unwrap_or(self.respawn), self.player.character());
        self.player.invuln = INVULN_TICKS;
        events.push(GameEvent::PlayerHurt);
        let Vec2 { x, y } = self.player.center();
        events.push(GameEvent::HelperJoined { x, y });
        if self.player.character() == Character::Lola {
            self.familiar = Some(Familiar::beside(&self.player, &self.level));
        }
    }

    /// A hero can stand with their feet at `feet`: a floor may have broken since,
    /// or a gate closed.
    pub(super) fn is_footing(&self, feet: Vec2) -> bool {
        let body = Player::spawn(feet).aabb();
        let (c0, c1) = body.tile_cols();
        let (r0, r1) = body.tile_rows();
        self.spikes_at(body).is_none()
            && (c0..=c1).any(|col| self.level.supports(col, r1 + 1))
            && !(r0..=r1).any(|row| (c0..=c1).any(|col| self.level.is_solid(col, row)))
    }

    fn kill(&mut self, foe: Foe, events: &mut Vec<GameEvent>) {
        if self.player.is_dead() {
            return;
        }
        self.fell_to = Some(foe);
        self.hit_by = Some(foe);
        self.player.end_dash(events);
        self.player.die(match foe {
            Foe::Pit => DeathCause::Pit,
            Foe::Time => DeathCause::Timeout,
            _ => DeathCause::Hit,
        });
        // Two players lose it together.
        if let Some(partner) = self.partner.as_mut().filter(|p| p.played) {
            partner.hero.end_dash(events);
            partner.hero.die(DeathCause::Hit);
            partner.stomp_chain = 0;
        }
        self.hearts = 0;
        self.lives = self.lives.saturating_sub(1);
        self.stomp_chain = 0;
        events.push(GameEvent::PlayerDied);
        if let Some(cat) = self.familiar.as_mut() {
            cat.mourn(events);
        }
    }

    /// Back at the last activated checkpoint (or the start) with full hearts
    /// and a full timer. Enemies return to their spawns; coins stay collected
    /// and the score stays.
    fn respawn(&mut self) {
        self.player = Player::spawn_as(self.respawn, self.player.character());
        if let Some(partner) = self.partner.as_mut() {
            *partner = Partner::join(partner.hero.character(), partner.played, &self.player);
        }
        self.platform_clock = 0;
        for cell in std::mem::take(&mut self.broken) {
            Arc::make_mut(&mut self.level).restore_block(cell);
        }
        // Before the boss: its arena ends at a closed gate.
        self.set_gates(false);
        self.hearts = MAX_HEARTS;
        self.life = Tally::default();
        self.time_left_ticks = self.level.rules().time_secs * TICKS_PER_SEC;
        self.boss = self.level.boss_spawn().map(|s| Boss::spawn(s, &self.level));
        self.stomp_chain = 0;
        self.enemies = spawn_enemies(&self.level, self.fate.seed);
        self.familiar =
            lola(&self.player, &self.partner).map(|lola| Familiar::beside(lola, &self.level));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::enemy::EnemyState;
    use crate::game::player::{DEATH_TICKS, INVULN_TICKS};

    fn world(map: &str) -> World {
        World::new(Level::parse(map).expect("test map parses"))
    }

    struct Run {
        world: World,
        events: Vec<GameEvent>,
    }

    impl Run {
        fn new(map: &str) -> Run {
            Run {
                world: world(map),
                events: Vec::new(),
            }
        }

        fn step(&mut self, input: Input) {
            self.world.step(&input, &mut self.events);
        }

        fn steps(&mut self, input: Input, n: usize) {
            for _ in 0..n {
                self.step(input);
            }
        }

        fn count(&self, want: impl Fn(&GameEvent) -> bool) -> usize {
            self.events.iter().filter(|e| want(e)).count()
        }
    }

    const RIGHT: Input = Input {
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
        second: crate::game::Pad::NONE,
        dash_pressed: false,
        slam_pressed: false,
        familiar_pressed: false,
        switch_pressed: false,
        wait_pressed: false,
        shake_pressed: false,
    };

    #[test]
    fn a_cat_strike_leaves_the_stomp_chain_alone() {
        let level = Level::parse(
            "\
..............
..............
..............
P....w........
##############",
        )
        .unwrap();
        let mut world = World::with_character(level, Character::Lola);
        // Lola is in the air, two stomps into a chain.
        world.player.body.y -= 60.0;
        world.player.on_ground = false;
        world.stomp_chain = 2;
        let mut events = Vec::new();
        let call = Input {
            familiar_pressed: true,
            ..Input::default()
        };
        world.step(&call, &mut events);
        while !events
            .iter()
            .any(|e| matches!(e, GameEvent::CatStruck { .. }))
        {
            assert!(world.tick < 200, "the cat strikes");
            // Hold her up there.
            world.player.vel = Vec2::ZERO;
            world.step(&Input::default(), &mut events);
        }
        assert_eq!(world.stomp_chain, 2);
        assert_eq!(world.score, CAT_SCORE);
    }

    #[test]
    fn coin_collected_once_with_one_event() {
        let mut run = Run::new(
            "\
.........
P..o.....
#########",
        );
        run.steps(RIGHT, 120);
        assert_eq!(run.world.coin_count(), 1);
        assert_eq!(run.world.score(), COIN_SCORE);
        assert!(run.world.coins()[0].collected());
        assert_eq!(
            run.count(|e| matches!(e, GameEvent::CoinCollected { .. })),
            1
        );
        let c = Cell::new(3, 1).center();
        assert!(run
            .events
            .contains(&GameEvent::CoinCollected { x: c.x, y: c.y }));
        // Walk back over it: nothing more.
        run.steps(
            Input {
                left: true,
                ..Input::default()
            },
            120,
        );
        assert_eq!(run.world.coin_count(), 1);
        assert_eq!(
            run.count(|e| matches!(e, GameEvent::CoinCollected { .. })),
            1
        );
    }

    #[test]
    fn checkpoint_event_once() {
        let mut run = Run::new(
            "\
.........
P...C....
#########",
        );
        run.steps(RIGHT, 120);
        run.steps(
            Input {
                left: true,
                ..Input::default()
            },
            120,
        );
        run.steps(RIGHT, 120);
        let base = Cell::new(4, 1).floor();
        assert_eq!(
            run.events
                .iter()
                .filter(|e| matches!(e, GameEvent::CheckpointReached { .. }))
                .collect::<Vec<_>>(),
            vec![&GameEvent::CheckpointReached {
                x: base.x,
                y: base.y
            }]
        );
        assert!(run.world.checkpoints()[0].activated());
        assert_eq!(run.world.respawn_point(), base);
    }

    /// The player at column 1 with a walker or hopper to the right.
    const ARENA: &str = "\
..............
..............
..............
..............
.P......w.....
##############";

    /// Puts the player directly above the first enemy, falling onto it.
    fn drop_onto_enemy(run: &mut Run) {
        let e = run.world.enemies[0].aabb();
        let p = &mut run.world.player;
        p.body.x = e.center_x() - p.body.w * 0.5;
        p.body.y = e.top() - p.body.h - 40.0;
        p.vel = Vec2::new(0.0, 300.0);
        p.on_ground = false;
    }

    #[test]
    fn stomp_squashes_bounces_and_scores() {
        let mut run = Run::new(ARENA);
        drop_onto_enemy(&mut run);
        let mut stomped_at = None;
        for t in 0..60 {
            run.step(Input::default());
            if run.count(|e| matches!(e, GameEvent::EnemyStomped { .. })) > 0 {
                stomped_at = Some(t);
                break;
            }
        }
        assert!(stomped_at.is_some(), "stomped: {:?}", run.events);
        assert!(matches!(
            run.world.enemies[0].state(),
            EnemyState::Squashed { .. }
        ));
        assert!(run.world.player().velocity().y < 0.0, "bounced");
        assert_eq!(run.world.score(), STOMP_SCORE);
        assert_eq!(run.world.hearts(), MAX_HEARTS, "no damage");
        assert_eq!(run.count(|e| *e == GameEvent::PlayerHurt), 0);
        // The squashed enemy disappears after its timer and never hurts.
        run.steps(Input::default(), 120);
        assert!(run.world.enemies().is_empty());
        assert_eq!(run.world.hearts(), MAX_HEARTS);
        assert_eq!(
            run.count(|e| matches!(e, GameEvent::EnemyStomped { .. })),
            1
        );
    }

    #[test]
    fn held_jump_bounces_higher_off_a_stomp() {
        let height = |jump: bool| {
            let mut run = Run::new(ARENA);
            drop_onto_enemy(&mut run);
            let input = Input {
                jump,
                ..Input::default()
            };
            let mut top = f32::MAX;
            for _ in 0..120 {
                run.step(input);
                top = top.min(run.world.player().aabb().top());
            }
            top
        };
        assert!(height(true) < height(false) - TILE);
    }

    #[test]
    fn chained_stomps_double_the_score() {
        let mut run = Run::new(
            "\
..............
..............
..............
..............
.P......ww....
##############",
        );
        drop_onto_enemy(&mut run);
        // Both walkers stacked under the player: wake them, then line them up.
        let second = run.world.enemies[0].aabb();
        run.world.enemies[1].body = second;
        run.step(Input::default());
        let e = run.world.enemies[0].aabb();
        run.world.enemies[1].body = e;
        run.world.enemies[1].prev_body = run.world.enemies[0].prev_body;
        run.steps(Input::default(), 30);
        let stomps = run.count(|e| matches!(e, GameEvent::EnemyStomped { .. }));
        assert_eq!(stomps, 2);
        assert_eq!(run.world.score(), STOMP_SCORE + 2 * STOMP_SCORE);
    }

    #[test]
    fn side_contact_hurts() {
        let mut run = Run::new(ARENA);
        run.steps(RIGHT, 240);
        assert_eq!(run.count(|e| *e == GameEvent::PlayerHurt), 1);
        assert_eq!(run.world.hearts(), MAX_HEARTS - 1);
        assert_eq!(
            run.count(|e| matches!(e, GameEvent::EnemyStomped { .. })),
            0
        );
        assert_eq!(
            run.world.enemies[0].state(),
            EnemyState::Walking,
            "still alive"
        );
    }

    #[test]
    fn invulnerability_prevents_a_second_hit() {
        let mut run = Run::new(ARENA);
        // Walk into the walker, then keep standing in it.
        let mut hurt_at = None;
        for t in 0..600 {
            run.step(RIGHT);
            if run.count(|e| *e == GameEvent::PlayerHurt) == 1 {
                hurt_at = Some(t);
                break;
            }
        }
        assert!(hurt_at.is_some());
        assert!(run.world.player().is_invulnerable());
        // Pin the walker onto the player for the whole invulnerable window.
        for _ in 0..INVULN_TICKS - 2 {
            let p = run.world.player().aabb();
            run.world.enemies[0].body.x = p.x;
            run.world.enemies[0].body.y = p.bottom() - run.world.enemies[0].body.h;
            run.world.enemies[0].prev_body = run.world.enemies[0].body;
            run.step(Input::default());
        }
        assert_eq!(run.count(|e| *e == GameEvent::PlayerHurt), 1, "only once");
        assert_eq!(run.world.hearts(), MAX_HEARTS - 1);
        assert_eq!(run.count(|e| *e == GameEvent::PlayerDied), 0);
    }

    #[test]
    fn last_heart_hit_costs_a_life() {
        let mut run = Run::new(ARENA);
        run.world.hearts = 1;
        run.steps(RIGHT, 240);
        assert_eq!(run.count(|e| *e == GameEvent::PlayerHurt), 0);
        assert_eq!(run.count(|e| *e == GameEvent::PlayerDied), 1);
        assert_eq!(run.world.lives(), START_LIVES - 1);
    }

    #[test]
    fn spikes_hurt_then_kill_on_the_last_heart() {
        let mut run = Run::new(
            "\
..........
P...^^^^^^
##########",
        );
        // Walk into the spikes and keep walking: the first touch costs a
        // heart, the next one (once invulnerability ends) the life.
        let mut died = false;
        for _ in 0..900 {
            run.step(RIGHT);
            if run.world.player().is_dead() {
                died = true;
                break;
            }
        }
        assert!(died);
        assert_eq!(run.count(|e| *e == GameEvent::PlayerHurt), 1);
        assert_eq!(run.count(|e| *e == GameEvent::PlayerDied), 1);
        assert_eq!(run.world.player().death_cause(), Some(DeathCause::Hit));
    }

    /// Ground, a checkpoint, then a pit.
    const PIT: &str = "\
..............
..............
P..C.....w....
######...#####";

    #[test]
    fn pit_death_costs_a_life_and_respawns_at_the_checkpoint() {
        let mut run = Run::new(PIT);
        let mut died = false;
        for _ in 0..600 {
            run.step(RIGHT);
            if run.world.player().is_dead() {
                died = true;
                break;
            }
        }
        assert!(died);
        assert_eq!(run.world.player().death_cause(), Some(DeathCause::Pit));
        assert_eq!(run.world.lives(), START_LIVES - 1);
        assert_eq!(run.count(|e| *e == GameEvent::PlayerDied), 1);
        assert_eq!(
            run.count(|e| matches!(e, GameEvent::CheckpointReached { .. })),
            1
        );
        // Let the death sequence run out.
        run.steps(Input::default(), DEATH_TICKS as usize + 1);
        assert!(!run.world.player().is_dead());
        assert_eq!(run.world.player().feet(), Cell::new(3, 2).floor());
        assert_eq!(run.world.hearts(), MAX_HEARTS);
        assert_eq!(run.world.lives(), START_LIVES - 1);
        assert_eq!(run.world.status(), WorldStatus::Playing);
        assert_eq!(run.count(|e| *e == GameEvent::PlayerDied), 1, "once");
        // Enemies are back at their spawns.
        assert_eq!(run.world.enemies().len(), 1);
    }

    #[test]
    fn game_over_after_the_last_life() {
        let mut run = Run::new(PIT);
        for life in 0..START_LIVES {
            let mut died = false;
            for _ in 0..600 {
                run.step(RIGHT);
                if run.world.player().is_dead() {
                    died = true;
                    break;
                }
            }
            assert!(died, "life {life}");
            run.steps(Input::default(), DEATH_TICKS as usize + 1);
        }
        assert_eq!(run.world.lives(), 0);
        assert_eq!(run.world.status(), WorldStatus::GameOver);
        assert_eq!(run.count(|e| *e == GameEvent::PlayerDied), 3);
        assert_eq!(run.count(|e| *e == GameEvent::GameOver), 1);
        // Nothing more happens once over.
        let tick = run.world.tick();
        run.steps(RIGHT, 60);
        assert_eq!(run.world.tick(), tick);
        assert_eq!(run.count(|e| *e == GameEvent::GameOver), 1);
    }

    #[test]
    fn running_out_of_time_costs_a_life_and_refills_the_timer() {
        let mut run = Run::new(PIT);
        run.world.time_left_ticks = 3;
        run.steps(Input::default(), 3);
        assert_eq!(run.world.player().death_cause(), Some(DeathCause::Timeout));
        assert_eq!(run.count(|e| *e == GameEvent::PlayerDied), 1);
        run.steps(Input::default(), DEATH_TICKS as usize + 1);
        assert_eq!(run.world.time_left_secs(), TIME_LIMIT_SECS);
    }

    #[test]
    fn goal_completes_the_level_with_a_time_bonus() {
        let mut run = Run::new(
            "\
..........
..........
..........
..........
P.......G.
##########",
        );
        run.steps(RIGHT, 300);
        assert_eq!(run.world.status(), WorldStatus::Complete);
        assert_eq!(run.count(|e| *e == GameEvent::LevelComplete), 1);
        assert!(run.world.time_left_secs() >= TIME_LIMIT_SECS - 2);
        assert_eq!(
            run.world.time_bonus(),
            run.world.time_left_secs() * TIME_BONUS_PER_SEC
        );
        assert_eq!(run.world.score(), run.world.time_bonus());
    }

    #[test]
    fn timer_counts_down() {
        let mut run = Run::new(PIT);
        assert_eq!(run.world.time_left_secs(), TIME_LIMIT_SECS);
        run.steps(Input::default(), 121);
        assert_eq!(run.world.time_left_secs(), TIME_LIMIT_SECS - 1);
        assert!((run.world.time_left() - (TIME_LIMIT_SECS as f32 - 121.0 * TICK)).abs() < 1e-3);
        assert_eq!(run.world.tick(), 121);
    }
}
