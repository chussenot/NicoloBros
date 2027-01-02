//! The simulation: physics, level, player, enemies and game state.
//!
//! Pure Rust and deterministic: no macroquad, no Sonomorph, no clock, no
//! randomness. [`Game::step`] advances exactly [`TICK`] seconds, so the same
//! inputs give the same game on any machine, and the whole game runs headless
//! in tests.
//!
//! # Driving it
//!
//! Each frame, the frontend builds an [`Input`], calls [`Game::step`] once per
//! elapsed [`TICK`] (fixed-timestep accumulator), then drains
//! [`Game::drain_events`] once and draws. `*_pressed` fields are edges: set
//! them for ONE step only (clear them after the first step of a frame), or a
//! press is seen twice — a doubled `pause_pressed` would pause and unpause.
//!
//! # Screens
//!
//! - [`Screen::Title`] --`start_pressed`--> [`Screen::Map`]: the hero walks
//!   the world's paths; `start_pressed` on a level --> [`Screen::Playing`],
//!   with the lives, score and coins of the [`Progress`]; `back_pressed` -->
//!   `Title`.
//! - `Playing` --`pause_pressed`--> [`Screen::Paused`]
//!   --`pause_pressed` or `start_pressed`--> `Playing`, or --`back_pressed`-->
//!   `Map`.
//! - Reaching the goal: [`GameEvent::LevelComplete`] and
//!   [`Screen::LevelComplete`]; `start_pressed` goes back to `Map`.
//! - Losing the last life: [`GameEvent::GameOver`] (after the death sequence)
//!   and [`Screen::GameOver`]; `start_pressed` goes back to `Map`, with fresh
//!   lives and no score.
//!
//! [`Game::with_level`] plays a single level with no map: its `Map` is `Title`.
//!
//! # What to draw: the read API
//!
//! [`Game::world`] is `Some` on every screen but `Title` and `Map` (on `Paused`,
//! `LevelComplete` and `GameOver` it is the frozen world, to draw behind the
//! overlay). Everything is in world pixels, y down, tiles [`TILE`] = 32 px.
//!
//! - [`World::level`]: [`Level::width`]/[`Level::height`] in tiles,
//!   [`Level::width_px`]/[`Level::height_px`] to clamp the camera,
//!   [`Level::tile`]`(tx, ty)` → [`Tile`] (`Air`, `Ground`, `Brick`, `OneWay`,
//!   `Spikes`).
//! - [`World::player`]: [`Player::aabb`], [`Player::feet`],
//!   [`Player::velocity`], [`Player::facing`], [`Player::on_ground`],
//!   [`Player::anim`] → [`PlayerAnim`] (`Idle`, `Walk`, `Run`, `Skid`, `Jump`,
//!   `Fall`, `Hurt`, `Dead`), [`Player::is_invulnerable`] (blink),
//!   [`Player::death_progress`].
//! - [`World::enemies`]: [`Enemy::kind`] ([`EnemyKind::Walker`],
//!   [`EnemyKind::Hopper`]), [`Enemy::aabb`], [`Enemy::facing`],
//!   [`Enemy::state`] → [`EnemyState`], [`Enemy::crouch_progress`] (hopper
//!   telegraph), [`Enemy::squash_progress`], [`Enemy::id`] (stable).
//! - [`World::familiar`]: Lola's cat, `None` for Nico: [`Familiar::feet`],
//!   [`Familiar::facing`], [`Familiar::anim`], [`Familiar::is_ready`] (eyes).
//! - [`World::coins`] (centre, `collected`), [`World::checkpoints`] (base,
//!   `activated`), [`World::goal`] (base).
//! - [`World::platforms`]: moving platforms and where they are now.
//! - HUD: [`World::score`], [`World::coin_count`], [`World::lives`],
//!   [`World::hearts`] / [`World::max_hearts`], [`World::time_left_secs`],
//!   [`World::time_bonus`] (on the victory screen).
//! - Animation clocks: [`World::tick`] (steps played in this session) and
//!   [`Game::ticks`] (every step since start, for the title screen).
//!
//! Tuning constants live next to what they tune: [`player`], [`enemy`],
//! [`world`].

// A maths function that differs from one system to the next would break that promise: see
// `clippy.toml`.
#![deny(clippy::disallowed_methods)]

pub mod autopilot;
pub mod boss;
pub mod campaign;
pub mod chance;
pub mod character;
pub mod dice;
pub mod enemy;
pub mod familiar;
pub mod fate;
pub mod habits;
pub mod journey;
pub mod lab;
pub mod level;
pub mod nemesis;
pub mod overworld;
pub mod party;
pub mod physics;
pub mod platform;
pub mod player;
pub mod replay;
pub mod run;
pub mod setup;
pub mod temper;
pub mod world;

#[cfg(test)]
mod tests;

use std::sync::Arc;

pub use crate::events::{GameEvent, Screen};
pub use boss::{Boss, BossKind, BossState};
pub use campaign::{Campaign, CampaignError, LevelDef, WorldDef};
pub use character::Character;
pub use enemy::{Enemy, EnemyKind, EnemyState};
pub use familiar::{Familiar, FamiliarAnim};
use journey::MapAction;
pub use journey::{Journey, Outcome, Progress};
pub use level::{BossSpawn, Cell, EnemySpawn, Level, LevelError, Rules, Theme, Tile, TILE};
pub use overworld::{Direction, Edge, Node, NodeKind, Overworld};
pub use party::Party;
pub use physics::{Aabb, Facing, Vec2};
pub use player::{DeathCause, Player, PlayerAnim};
pub use run::{Plan, Rooms, Run};
pub use setup::{Begin, Setup};
pub use world::{Carry, Checkpoint, Coin, Exit, Goal, World, WorldStatus};

/// One simulation step, in seconds.
pub const TICK: f32 = 1.0 / 120.0;

/// The player's controls for one step. `*_pressed` fields are edges (true on
/// the step the button went down); the others are levels (held).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    /// Jump button held (variable jump height).
    pub jump: bool,
    /// Jump button went down this step.
    pub jump_pressed: bool,
    /// Run modifier held.
    pub run: bool,
    /// Start / confirm went down this step (menus, restart).
    pub start_pressed: bool,
    /// Pause went down this step.
    pub pause_pressed: bool,
    /// Dash went down this step (ignored by characters that cannot dash).
    pub dash_pressed: bool,
    /// The cat was called this step (ignored by characters without one).
    pub familiar_pressed: bool,
    /// Down went down this step: Nico's slam, in the air.
    pub slam_pressed: bool,
    /// Switch went down this step: play the other hero.
    pub switch_pressed: bool,
    /// Wait went down this step: the other hero stays there, or comes again.
    pub wait_pressed: bool,
    /// Shake went down this step: draw again every zone that is not anchored.
    pub shake_pressed: bool,
    /// Up and down held: on the title and the map only.
    pub up: bool,
    pub down: bool,
    /// Back went down this step: from the map to the title, and from the
    /// pause screen out of the level.
    pub back_pressed: bool,
    /// The second player's controls, when there is one.
    pub second: Pad,
}

/// What the second player can do in a level: the same as the first, without the
/// menus. Fields as in [`Input`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pad {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub jump_pressed: bool,
    pub run: bool,
    pub dash_pressed: bool,
    pub familiar_pressed: bool,
    pub slam_pressed: bool,
}

impl Pad {
    /// Nothing pressed.
    pub const NONE: Pad = Pad {
        left: false,
        right: false,
        jump: false,
        jump_pressed: false,
        run: false,
        dash_pressed: false,
        familiar_pressed: false,
        slam_pressed: false,
    };
}

impl From<Pad> for Input {
    fn from(pad: Pad) -> Input {
        Input {
            left: pad.left,
            right: pad.right,
            jump: pad.jump,
            jump_pressed: pad.jump_pressed,
            run: pad.run,
            dash_pressed: pad.dash_pressed,
            familiar_pressed: pad.familiar_pressed,
            slam_pressed: pad.slam_pressed,
            ..Input::default()
        }
    }
}

/// What the game plays from the title screen.
#[derive(Debug)]
enum Mode {
    /// One level, over and over: from the title and back to it.
    Single(Arc<Level>),
    /// The worlds and their maps.
    Campaign(Box<Journey>),
}

/// The whole game: which screen is showing and the world in play.
#[derive(Debug)]
pub struct Game {
    screen: Screen,
    mode: Mode,
    /// A fate run, played instead of `mode` until it is left.
    run: Option<Box<Run>>,
    world: Option<World>,
    events: Vec<GameEvent>,
    ticks: u64,
    high_score: u32,
    party: Party,
    /// The chance of the next level entered; one more after each.
    seed: u64,
    /// Directions held at the last step (in [`Direction::ALL`]'s order), to
    /// turn them into edges in menus and on the map.
    prev_dirs: [bool; 4],
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    /// One level only ([`Level::level1`]), without the map. The tests' game.
    pub fn new() -> Self {
        Self::with_level(Level::level1())
    }

    /// On the title screen, playing only `level` when started.
    pub fn with_level(level: Level) -> Self {
        Self::with_mode(Mode::Single(Arc::new(level)))
    }

    /// The real game: on the title screen, the campaign taken up where
    /// `progress` left it.
    pub fn campaign(campaign: Arc<Campaign>, progress: Progress) -> Self {
        let high_score = progress.high_score;
        let party = progress.party();
        let journey = Journey::new(campaign, progress);
        Self {
            high_score,
            party,
            ..Self::with_mode(Mode::Campaign(Box::new(journey)))
        }
    }

    fn with_mode(mode: Mode) -> Self {
        Self {
            screen: Screen::Title,
            mode,
            run: None,
            world: None,
            events: Vec::new(),
            ticks: 0,
            high_score: 0,
            party: Party::default(),
            seed: 0,
            prev_dirs: [false; 4],
        }
    }

    /// Starts level `level` of world `world` at once (indices, as
    /// [`Campaign::find`] gives them), open or not. Does nothing in a
    /// single-level game.
    pub fn play_level(&mut self, world: usize, level: usize) {
        if let Mode::Campaign(journey) = &mut self.mode {
            journey.progress_mut().set_party(self.party);
            journey.jump_to(world, level);
            self.enter_level();
        }
    }

    /// From the title screen, starts the fate run of `seed`, the same for everybody.
    pub fn start_run(&mut self, seed: u64) {
        self.begin_run(seed, false);
    }

    /// The same, where this player's nemesis may wait.
    pub fn start_own_run(&mut self, seed: u64) {
        self.begin_run(seed, true);
    }

    fn begin_run(&mut self, seed: u64, own: bool) {
        if self.screen == Screen::Title {
            let plan = Plan::draw(&Rooms::shipped(), seed, self.party);
            self.enter_run(Run::new(plan, own));
        }
    }

    fn enter_run(&mut self, run: Run) {
        self.world = Some(run.enter());
        self.run = Some(Box::new(run));
        self.screen = Screen::Playing;
    }

    /// The fate run under way, or just over.
    pub fn run(&self) -> Option<&Run> {
        self.run.as_deref()
    }

    /// The world of a run is over: on to the next room, if there is one.
    fn next_room(&mut self) {
        let (Some(run), Some(world)) = (self.run.as_mut(), self.world.as_ref()) else {
            return;
        };
        if let Mode::Campaign(journey) = &mut self.mode {
            if run.nemesis().is_some() && world.exit().is_some() {
                journey.progress_mut().archive.settle();
            }
        }
        if run.leave(world) {
            if let Mode::Campaign(journey) = &self.mode {
                run.expect(&journey.progress().archive.falls);
            }
            let met = run.nemesis().is_some();
            self.world = Some(run.enter());
            // Only the last room is an end to be heard and seen.
            self.events.retain(|e| *e != GameEvent::LevelComplete);
            if met {
                self.events.push(GameEvent::NemesisMet);
            }
            return;
        }
        self.screen = match run.won() {
            true => Screen::LevelComplete,
            false => Screen::GameOver,
        };
        if let Mode::Campaign(journey) = &mut self.mode {
            journey.progress_mut().archive.keep(run, world.score());
        }
    }

    /// Leaves a run before its end. It counts as played: how far it went is kept.
    fn give_up(&mut self) {
        if let (Some(run), Some(world), Mode::Campaign(journey)) =
            (&self.run, &self.world, &mut self.mode)
        {
            let archive = &mut journey.progress_mut().archive;
            // Beaten is beaten, whichever way its room is left.
            if run.nemesis().is_some() && world.boss().is_none_or(Boss::is_defeated) {
                archive.settle();
            }
            archive.keep(run, world.score());
        }
        self.leave_level();
    }

    fn enter_level(&mut self) {
        let world = match &mut self.mode {
            Mode::Single(level) => World::enter(Arc::clone(level), self.party, Carry::default()),
            Mode::Campaign(journey) => World::enter(
                Arc::clone(&journey.level().level),
                self.party,
                journey.progress().carry(),
            ),
        };
        self.world = Some(world.with_seed(self.seed));
        self.seed = self.seed.wrapping_add(1);
        self.screen = Screen::Playing;
    }

    /// From a level's end, or the pause screen: back to the map, or to the
    /// title when there is no map.
    fn leave_level(&mut self) {
        self.world = None;
        if self.run.take().is_some() {
            self.screen = Screen::Title;
            return;
        }
        self.screen = match &mut self.mode {
            Mode::Single(_) => Screen::Title,
            Mode::Campaign(journey) => {
                journey.open_map();
                Screen::Map
            }
        };
    }

    /// Advance the game by one [`TICK`].
    pub fn step(&mut self, input: &Input) {
        self.ticks += 1;
        let dirs = [input.left, input.right, input.up, input.down];
        let prev = std::mem::replace(&mut self.prev_dirs, dirs);
        let pressed = (0..4)
            .find(|&i| dirs[i] && !prev[i])
            .map(|i| Direction::ALL[i]);
        match self.screen {
            Screen::Title => {
                match pressed {
                    Some(Direction::Left | Direction::Right) => {
                        self.party.lead = self.party.lead.other();
                    }
                    Some(Direction::Up) => self.party = self.party.turn(false),
                    Some(Direction::Down) => self.party = self.party.turn(true),
                    None => {}
                }
                if input.start_pressed {
                    match &mut self.mode {
                        Mode::Single(_) => self.enter_level(),
                        Mode::Campaign(journey) => {
                            journey.progress_mut().set_party(self.party);
                            journey.open_map();
                            self.screen = Screen::Map;
                        }
                    }
                }
            }
            Screen::Map => {
                let Mode::Campaign(journey) = &mut self.mode else {
                    self.screen = Screen::Title;
                    return;
                };
                match journey.step(input, pressed, &mut self.events) {
                    MapAction::Stay => {}
                    MapAction::Enter(_) => self.enter_level(),
                    MapAction::Title => self.screen = Screen::Title,
                }
            }
            Screen::Playing => {
                if input.pause_pressed {
                    self.screen = Screen::Paused;
                    return;
                }
                let Some(world) = self.world.as_mut() else {
                    self.screen = Screen::Title;
                    return;
                };
                let before = self.events.len();
                world.step(input, &mut self.events);
                if let Some(run) = &self.run {
                    let fell = self.events[before..].contains(&GameEvent::PlayerDied);
                    if let (Mode::Campaign(journey), true) = (&mut self.mode, fell) {
                        if let Some(fall) = run.fall(world) {
                            journey.progress_mut().archive.remember(fall);
                        }
                    }
                    if world.status() != WorldStatus::Playing {
                        self.next_room();
                    }
                    return;
                }
                self.screen = match world.status() {
                    WorldStatus::Playing => return,
                    WorldStatus::Complete => Screen::LevelComplete,
                    WorldStatus::GameOver => Screen::GameOver,
                };
                self.high_score = self.high_score.max(world.score());
                if let Mode::Campaign(journey) = &mut self.mode {
                    journey.finish(world);
                    journey.progress_mut().high_score = self.high_score;
                }
            }
            Screen::Paused => {
                if input.back_pressed && self.run.is_some() {
                    self.give_up();
                    return;
                }
                if input.back_pressed {
                    if let (Mode::Campaign(journey), Some(world)) = (&mut self.mode, &self.world) {
                        // Mid-death, with the last life already counted: the
                        // run is over, not saved by leaving.
                        self.high_score = self.high_score.max(world.score());
                        journey.finish(world);
                        journey.progress_mut().high_score = self.high_score;
                        self.leave_level();
                        return;
                    }
                }
                if input.pause_pressed || input.start_pressed {
                    self.screen = Screen::Playing;
                }
            }
            Screen::LevelComplete | Screen::GameOver => {
                if !input.start_pressed {
                    return;
                }
                let lost = self.run.as_ref().filter(|run| !run.won());
                match lost.filter(|_| !input.back_pressed).map(|run| run.again()) {
                    Some(run) => self.enter_run(run),
                    None => self.leave_level(),
                }
            }
        }
    }

    /// The campaign under way; `None` in a single-level game.
    pub fn journey(&self) -> Option<&Journey> {
        match &self.mode {
            Mode::Single(_) => None,
            Mode::Campaign(journey) => Some(journey),
        }
    }

    /// The events since the last call, each exactly once.
    pub fn drain_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }

    /// The session in play: `Some` on every screen but [`Screen::Title`].
    pub fn world(&self) -> Option<&World> {
        self.world.as_ref()
    }

    /// Every step since the game started, on any screen. Monotonic.
    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    /// A hash of everything that decides how the game goes on, on any screen. Like
    /// [`World::state_hash`], not for every step of a game that is played.
    pub fn state_hash(&self) -> u64 {
        use std::fmt::Write;
        // Every field by name: a new one does not compile until it is here.
        let Game {
            screen,
            mode,
            run,
            world,
            // Heard and seen, and nothing else.
            events: _,
            ticks,
            high_score,
            party,
            seed,
            prev_dirs,
        } = self;
        let mut hasher = replay::Hasher::new();
        let world = world.as_ref().map(World::state_hash);
        let journey = match mode {
            Mode::Single(_) => None,
            Mode::Campaign(journey) => Some(journey.state()),
        };
        let run = run.as_ref().map(|run| run.state());
        write!(
            hasher,
            "{screen:?}{world:?}{journey:?}{run:?}{ticks}{high_score}{party:?}{seed}{prev_dirs:?}"
        )
        .expect("a hasher takes everything");
        hasher.finish()
    }

    /// The character picked for the next run.
    pub fn character(&self) -> Character {
        self.party.lead
    }

    /// Who comes along on the next run.
    pub fn party(&self) -> Party {
        self.party
    }

    /// Sets what chance has in store from the next level on. 0 until then: whoever
    /// wants a new game each time brings a number of their own.
    pub fn set_seed(&mut self, seed: u64) {
        self.seed = seed;
    }

    /// Picks the heroes for the next run (what the title screen does).
    pub fn set_party(&mut self, party: Party) {
        self.party = party;
    }

    /// Picks the character for the next run (what the title screen does).
    pub fn set_character(&mut self, character: Character) {
        self.party.lead = character;
    }

    /// Best final score of any finished run (goal or game over) since start.
    pub fn high_score(&self) -> u32 {
        self.high_score
    }
}
