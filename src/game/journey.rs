//! Travelling the worlds: where the hero stands on the map, which paths are
//! open, and everything the save file keeps.
//!
//! A path opens when a level at one of its ends is cleared; a secret path,
//! when a level at one of its ends is left by its secret exit. The path from
//! the start of a world is always open. Nothing ever closes again.

use std::collections::BTreeSet;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::campaign::{Campaign, LevelDef, WorldDef};
use super::nemesis::{Fall, HISTORY};
use super::overworld::{Direction, NodeKind, STAR};
use super::world::{Carry, Exit, World};
use super::{Character, Input, Party, Run};
use crate::events::GameEvent;

/// Steps the hero takes to cross one cell of the map (0.1 s).
pub const STEP_TICKS: u32 = 12;
/// Lives for clearing a star level the first time.
pub const STAR_LIVES: u32 = 1;
/// The most lives a player can hold.
pub const MAX_LIVES: u32 = 99;

/// What is kept of fate runs: how they ended, and nothing that makes the next one easier.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Archive {
    pub played: u32,
    pub won: u32,
    pub best_score: u32,
    /// The most rooms crossed in a run.
    pub furthest: u32,
    /// Nemeses beaten.
    pub settled: u32,
    /// The last lives lost, oldest first, at most [`HISTORY`]: what a nemesis is made of.
    #[serde(deserialize_with = "super::nemesis::falls")]
    pub falls: Vec<Fall>,
}

impl Archive {
    pub(crate) fn remember(&mut self, fall: Fall) {
        self.falls.push(fall);
        let old = self.falls.len().saturating_sub(HISTORY);
        self.falls.drain(..old);
    }

    /// The nemesis is beaten. What it was made of is forgotten, and lives lost to it too.
    pub(crate) fn settle(&mut self) {
        self.settled = self.settled.saturating_add(1);
        self.falls.clear();
    }

    pub(crate) fn keep(&mut self, run: &Run, score: u32) {
        self.played = self.played.saturating_add(1);
        self.won = self.won.saturating_add(u32::from(run.won()));
        self.best_score = self.best_score.max(score);
        self.furthest = self.furthest.max(run.crossed() as u32);
    }
}

/// The version of the saves this game writes, and the last it can read. It goes up when
/// what a save says changes meaning, not when a field is added.
pub const SAVE_VERSION: u32 = 1;

/// What the save file keeps. Levels are named by [`LevelDef::key`], so adding
/// or reordering worlds does not invalidate a save.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    /// Saves from before there were versions lack it, and mean the same as the first.
    pub version: u32,
    pub lives: u32,
    pub score: u32,
    pub coins: u32,
    pub high_score: u32,
    pub character: Character,
    /// The other hero comes along. Saves from before there were two lack it.
    pub both: bool,
    /// A second player plays the other hero.
    pub two_players: bool,
    /// The world (its folder) and the place on its map: `"start"`, `"exit"`
    /// or a level id.
    pub world: String,
    pub place: String,
    /// Levels finished at their goal.
    pub cleared: BTreeSet<String>,
    /// Levels left by their secret exit.
    pub secrets: BTreeSet<String>,
    /// A table: after every plain value, as TOML wants it.
    pub archive: Archive,
}

impl Default for Progress {
    fn default() -> Self {
        let carry = Carry::default();
        Self {
            version: SAVE_VERSION,
            lives: carry.lives,
            score: carry.score,
            coins: carry.coins,
            high_score: 0,
            character: Character::default(),
            both: false,
            two_players: false,
            world: String::new(),
            place: String::new(),
            cleared: BTreeSet::new(),
            secrets: BTreeSet::new(),
            archive: Archive::default(),
        }
    }
}

impl Progress {
    /// Nothing has been cleared yet.
    pub fn is_new(&self) -> bool {
        self.cleared.is_empty()
    }

    /// Who plays.
    pub fn party(&self) -> Party {
        Party {
            lead: self.character,
            both: self.both,
            two_players: self.two_players,
        }
    }

    pub(crate) fn set_party(&mut self, party: Party) {
        (self.character, self.both) = (party.lead, party.both);
        self.two_players = party.two_players;
    }

    pub fn carry(&self) -> Carry {
        Carry {
            lives: self.lives.clamp(1, MAX_LIVES),
            score: self.score,
            coins: self.coins,
        }
    }

    fn keep(&mut self, carry: Carry) {
        self.lives = carry.lives.min(MAX_LIVES);
        self.score = carry.score;
        self.coins = carry.coins;
    }
}

/// What clearing a level brought.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub exit: Exit,
    /// Lives won (a star level's first time).
    pub lives: u32,
    /// The last boss fell for the first time: the story is over.
    pub finale: bool,
}

/// What a step on the map asks of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MapAction {
    Stay,
    /// Enter this level (an index into the world's levels).
    Enter(usize),
    Title,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Walk {
    edge: usize,
    /// From the edge's second end to its first.
    reversed: bool,
    ticks: u32,
}

/// A player's way through the campaign.
#[derive(Clone, Debug)]
pub struct Journey {
    campaign: Arc<Campaign>,
    progress: Progress,
    world: usize,
    node: usize,
    walk: Option<Walk>,
    /// Where the hero was before `--level` put them elsewhere.
    home: (usize, usize),
    /// The level last entered (an index into the world's levels).
    level: usize,
    outcome: Option<Outcome>,
    /// Paths the last level opened, shown drawing themselves on the map.
    opened: Vec<usize>,
    /// Steps since the map was last entered.
    map_ticks: u32,
}

impl Journey {
    /// Picks up where `progress` stands. Names it does not know (from another
    /// version's save) are ignored: the hero then starts at the first world. A
    /// place no open path touches is no place to be either: back to the start
    /// of that world.
    pub fn new(campaign: Arc<Campaign>, progress: Progress) -> Journey {
        let known = campaign.worlds.iter().position(|w| w.key == progress.world);
        let world = known.unwrap_or(0);
        let place = known.map_or("start", |_| &progress.place);
        let node = node_named(&campaign.worlds[world], place);
        let mut journey = Journey {
            campaign,
            progress,
            world,
            node,
            walk: None,
            home: (world, node),
            level: 0,
            outcome: None,
            opened: Vec::new(),
            map_ticks: 0,
        };
        if journey.is_stranded() {
            journey.node = node_named(&journey.campaign.worlds[world], "start");
        }
        journey.home = (world, journey.node);
        journey.stand_at(world, journey.node);
        journey
    }

    /// On a place other than the start that no open path touches.
    fn is_stranded(&self) -> bool {
        let map = &self.campaign.worlds[self.world].map;
        let on_a_path = map
            .edges()
            .iter()
            .enumerate()
            .any(|(e, edge)| edge.ends.contains(&self.node) && self.is_open(e));
        map.nodes()[self.node].kind != NodeKind::Start && !on_a_path
    }

    /// All of it but the campaign, which never changes, for [`super::Game::state_hash`].
    pub(super) fn state(&self) -> impl std::fmt::Debug + '_ {
        let Journey {
            campaign: _,
            progress,
            world,
            node,
            walk,
            home,
            level,
            outcome,
            opened,
            map_ticks,
        } = self;
        let places = (world, node, walk, home, level);
        (progress, places, outcome, opened, map_ticks)
    }

    pub fn campaign(&self) -> &Campaign {
        &self.campaign
    }

    pub fn progress(&self) -> &Progress {
        &self.progress
    }

    pub(crate) fn progress_mut(&mut self) -> &mut Progress {
        &mut self.progress
    }

    /// The world the hero is in, and its index.
    pub fn world(&self) -> (&WorldDef, usize) {
        (&self.campaign.worlds[self.world], self.world)
    }

    /// The level in play, or last played.
    pub fn level(&self) -> &LevelDef {
        &self.campaign.worlds[self.world].levels[self.level]
    }

    /// The node the hero stands on, or is leaving.
    pub fn node(&self) -> usize {
        self.node
    }

    /// The level under the hero's feet; `None` on the way, or elsewhere.
    pub fn level_here(&self) -> Option<&LevelDef> {
        if self.walk.is_some() {
            return None;
        }
        self.level_at(self.node)
    }

    /// What the level just finished brought.
    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// Steps since the map was last entered.
    pub fn map_ticks(&self) -> u32 {
        self.map_ticks
    }

    /// This path opened with the level just cleared.
    pub fn just_opened(&self, edge: usize) -> bool {
        self.opened.contains(&edge)
    }

    /// Where the hero is on the map, in cells, and the direction they face
    /// (-1 or 1) if it is known.
    pub fn hero(&self) -> ((f32, f32), Option<f32>) {
        let map = &self.campaign.worlds[self.world].map;
        let Some(walk) = self.walk else {
            let c = map.nodes()[self.node].cell;
            return ((c.x as f32, c.y as f32), None);
        };
        let cells = &map.edges()[walk.edge].cells;
        let cell = |i: u32| {
            let i = (i as usize).min(cells.len() - 1);
            if walk.reversed {
                cells[cells.len() - 1 - i]
            } else {
                cells[i]
            }
        };
        let i = walk.ticks / STEP_TICKS;
        let t = (walk.ticks % STEP_TICKS) as f32 / STEP_TICKS as f32;
        let (a, b) = (cell(i), cell(i + 1));
        let at = (
            a.x as f32 + (b.x - a.x) as f32 * t,
            a.y as f32 + (b.y - a.y) as f32 * t,
        );
        let dx = (b.x - a.x) as f32;
        (at, (dx != 0.0).then_some(dx))
    }

    pub fn is_walking(&self) -> bool {
        self.walk.is_some()
    }

    fn level_at(&self, node: usize) -> Option<&LevelDef> {
        let world = &self.campaign.worlds[self.world];
        match &world.map.nodes().get(node)?.kind {
            NodeKind::Level(id) => world.level(id),
            _ => None,
        }
    }

    /// The level at `node` has been cleared.
    pub fn is_cleared(&self, node: usize) -> bool {
        self.level_at(node)
            .is_some_and(|l| self.progress.cleared.contains(&l.key))
    }

    /// The path `edge` of this world can be walked.
    pub fn is_open(&self, edge: usize) -> bool {
        let map = &self.campaign.worlds[self.world].map;
        let edge = &map.edges()[edge];
        edge.ends.iter().any(|&n| {
            if edge.secret {
                self.level_at(n)
                    .is_some_and(|l| self.progress.secrets.contains(&l.key))
            } else {
                map.nodes()[n].kind == NodeKind::Start || self.is_cleared(n)
            }
        })
    }

    /// The hero has arrived at the map from a level or the title.
    pub(crate) fn open_map(&mut self) {
        // Only `--level` leads to a place the map does not.
        if self.is_stranded() {
            let (world, node) = self.home;
            self.stand_at(world, node);
        }
        self.map_ticks = 0;
    }

    /// One step on the map. `pressed` is a direction that went down now.
    pub(crate) fn step(
        &mut self,
        input: &Input,
        pressed: Option<Direction>,
        events: &mut Vec<GameEvent>,
    ) -> MapAction {
        self.map_ticks = self.map_ticks.saturating_add(1);
        if self.map_ticks == 1 && !self.opened.is_empty() {
            events.push(GameEvent::PathOpened);
        }
        if let Some(walk) = self.walk.as_mut() {
            walk.ticks += 1;
            let edge = &self.campaign.worlds[self.world].map.edges()[walk.edge];
            if walk.ticks >= (edge.cells.len() as u32 - 1) * STEP_TICKS {
                let to = edge.ends[usize::from(!walk.reversed)];
                self.stand_at(self.world, to);
                self.cross_border();
            }
            return MapAction::Stay;
        }
        if input.back_pressed {
            return MapAction::Title;
        }
        if input.start_pressed {
            if let Some(here) = self.level_here() {
                let id = here.id.clone();
                let levels = &self.campaign.worlds[self.world].levels;
                let index = levels.iter().position(|l| l.id == id).unwrap_or(0);
                self.enter(index);
                return MapAction::Enter(index);
            }
            self.cross_border();
            return MapAction::Stay;
        }
        if let Some(dir) = pressed {
            let map = &self.campaign.worlds[self.world].map;
            if let Some((edge, reversed)) = map.path_from(self.node, dir) {
                if self.is_open(edge) {
                    self.opened.clear();
                    self.walk = Some(Walk {
                        edge,
                        reversed,
                        ticks: 0,
                    });
                    events.push(GameEvent::MapMoved);
                }
            }
        }
        MapAction::Stay
    }

    /// Starts level `index` of this world.
    pub(crate) fn enter(&mut self, index: usize) {
        self.level = index;
        self.outcome = None;
        self.opened.clear();
    }

    /// Goes straight to a level, for `--level`.
    pub(crate) fn jump_to(&mut self, world: usize, level: usize) {
        let kind = NodeKind::Level(self.campaign.worlds[world].levels[level].id.clone());
        let node = self.campaign.worlds[world].map.find(&kind).unwrap_or(0);
        self.home = (self.world, self.node);
        self.stand_at(world, node);
        self.enter(level);
    }

    /// The level is over: cleared, lost for good, or left from the pause
    /// screen (`exit` is `None` for the last two).
    pub(crate) fn finish(&mut self, played: &World) {
        self.progress.keep(played.carry());
        let Some(exit) = played.exit() else {
            if played.lives() == 0 {
                self.progress.keep(Carry::default());
            }
            return;
        };
        let map = &self.campaign.worlds[self.world].map;
        let count = map.edges().len();
        let before: Vec<bool> = (0..count).map(|e| self.is_open(e)).collect();
        let level = self.level();
        let (key, star, boss) = (
            level.key.clone(),
            level.id == STAR,
            level.level.boss_spawn().is_some(),
        );
        let first = match exit {
            // A level left by its secret exit was not finished: the way on
            // from its goal stays shut.
            Exit::Secret => self.progress.secrets.insert(key),
            Exit::Goal => self.progress.cleared.insert(key),
        };
        let lives = if first && star { STAR_LIVES } else { 0 };
        self.progress.lives = (self.progress.lives + lives).min(MAX_LIVES);
        self.outcome = Some(Outcome {
            exit,
            lives,
            finale: first && boss && self.world + 1 == self.campaign.worlds.len(),
        });
        self.opened = (0..count)
            .filter(|&e| !before[e] && self.is_open(e))
            .collect();
    }

    fn stand_at(&mut self, world: usize, node: usize) {
        self.world = world;
        self.node = node;
        self.walk = None;
        let def = &self.campaign.worlds[world];
        self.progress.world = def.key.clone();
        self.progress.place = match &def.map.nodes()[node].kind {
            NodeKind::Start => "start".to_owned(),
            NodeKind::Exit => "exit".to_owned(),
            NodeKind::Level(id) => id.clone(),
        };
    }

    /// On the way out of a world, goes on into the next (or back into the
    /// previous one).
    fn cross_border(&mut self) {
        let worlds = &self.campaign.worlds;
        let (next, arrive) = match worlds[self.world].map.nodes()[self.node].kind {
            NodeKind::Exit => (self.world + 1, NodeKind::Start),
            NodeKind::Start => (self.world.wrapping_sub(1), NodeKind::Exit),
            NodeKind::Level(_) => return,
        };
        let node = worlds.get(next).and_then(|w| w.map.find(&arrive));
        if let Some(node) = node {
            self.opened.clear();
            self.map_ticks = 1;
            self.stand_at(next, node);
        }
    }
}

fn node_named(world: &WorldDef, place: &str) -> usize {
    let kind = match place {
        "exit" => NodeKind::Exit,
        "start" | "" => NodeKind::Start,
        id => NodeKind::Level(id.to_owned()),
    };
    world
        .map
        .find(&kind)
        .or_else(|| world.map.find(&NodeKind::Start))
        .unwrap_or(0)
}
