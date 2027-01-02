//! A fate run: a way drawn from a seed through rooms made by hand.
//!
//! A room is a file of `rooms/`: a level (see [`super::level`]) under a few lines that
//! say what it is for. Three characters are slots, which the [`Director`] fills: `e` an
//! opponent, `t` a trap, `r` a reward. A fourth, `n`, is for the monster a [`Nemesis`]
//! brings. A second exit `S` makes a fork of it.
//!
//! Where both ways on would lead to one room, `S` is taken out: a fork is a choice.
//!
//! [`Plan::draw`] makes the whole run before the first step: rooms, what is in them, and
//! which exit leads where. Playing it draws no more rooms, and the director never touches
//! a world in play. Each room is then a [`World`] of its own, with its own seed; hearts
//! are full again in each, and lives, score, coins and what opponents learned go on.

use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;

use super::chance::{Stream, Streams, Table};
use super::enemy::EnemyKind;
use super::habits::Habits;
use super::level::{Level, LevelError, Rules, Theme};
use super::nemesis::{Fall, Nemesis};
use super::world::{Carry, Exit, World};
use super::{Character, Party};

/// What a room is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Start,
    Traversal,
    Encounter,
    Reward,
    Fate,
    Rest,
    Boss,
    Exit,
}

impl Kind {
    pub const ALL: [Kind; 8] = [
        Kind::Start,
        Kind::Traversal,
        Kind::Encounter,
        Kind::Reward,
        Kind::Fate,
        Kind::Rest,
        Kind::Boss,
        Kind::Exit,
    ];

    /// As in a room's file, and on the signs at a fork.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Start => "start",
            Kind::Traversal => "traversal",
            Kind::Encounter => "encounter",
            Kind::Reward => "reward",
            Kind::Fate => "fate",
            Kind::Rest => "rest",
            Kind::Boss => "boss",
            Kind::Exit => "exit",
        }
    }
}

macro_rules! files {
    ($($name:literal)*) => { [$(($name, include_str!(concat!("../../rooms/", $name, ".txt")))),*] };
}

/// Every room: its file's name, and its text.
const ROOMS: [(&str, &str); 21] = files! {
    "threshold"
    "stepping-planks" "springboard" "ferry" "fork"
    "patrol" "pens" "islands" "steps" "two-storeys"
    "treasury" "attic" "cellar"
    "wager" "doubt"
    "camp" "spring-garden"
    "king" "queen" "spines"
    "daylight"
};

/// The hardest a room can be.
pub const MAX_DIFFICULTY: u32 = 3;

/// A room as its author wrote it, slots empty.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    /// Its file's name.
    pub key: String,
    pub name: String,
    pub kind: Kind,
    /// From 1 to [`MAX_DIFFICULTY`].
    pub difficulty: u32,
    pub themes: Vec<Theme>,
    /// The hero without whom it cannot be crossed.
    pub needs: Option<Character>,
    map: String,
}

/// A room that does not load: which, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomError {
    pub room: String,
    pub why: String,
}

impl fmt::Display for RoomError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rooms/{}.txt: {}", self.room, self.why)
    }
}

impl std::error::Error for RoomError {}

impl Room {
    /// Reads a room: `key: value` lines, an empty line, and a level.
    pub fn parse(key: &str, src: &str) -> Result<Room, RoomError> {
        let fail = |why: String| RoomError {
            room: key.into(),
            why,
        };
        let src = src.replace("\r\n", "\n");
        let (head, map) = src
            .split_once("\n\n")
            .ok_or_else(|| fail("no empty line between what it is and its map".into()))?;
        let (mut name, mut kind, mut difficulty) = (None, None, None);
        let (mut themes, mut needs) = (Vec::new(), None);
        let mut fields = HashSet::new();
        for line in head.lines() {
            let (field, value) = line
                .split_once(':')
                .map(|(field, value)| (field.trim(), value.trim()))
                .ok_or_else(|| fail(format!("{line:?} is not `key: value`")))?;
            let bad = || fail(format!("{field} cannot be {value:?}"));
            if !fields.insert(field) {
                return Err(fail(format!("{field} twice")));
            }
            match field {
                "name" => name = Some(value.to_owned()).filter(|name| !name.is_empty()),
                "kind" => {
                    let found = Kind::ALL.into_iter().find(|kind| kind.name() == value);
                    kind = Some(found.ok_or_else(bad)?);
                }
                "difficulty" => {
                    let number = value.parse().ok();
                    let good = number.filter(|d| (1..=MAX_DIFFICULTY).contains(d));
                    difficulty = Some(good.ok_or_else(bad)?);
                }
                "themes" => {
                    for theme in value.split_whitespace() {
                        themes.push(match theme {
                            "meadow" => Theme::Meadow,
                            "cave" => Theme::Cave,
                            "glacier" => Theme::Glacier,
                            _ => return Err(bad()),
                        });
                    }
                }
                "needs" => {
                    let mut heroes = Character::ALL.into_iter();
                    let found = heroes.find(|hero| hero.name().eq_ignore_ascii_case(value));
                    needs = Some(found.ok_or_else(bad)?);
                }
                _ => return Err(fail(format!("{field} is not something a room has"))),
            }
        }
        if themes.is_empty() {
            return Err(fail("no themes".into()));
        }
        let room = Room {
            key: key.into(),
            name: name.ok_or_else(|| fail("no name".into()))?,
            kind: kind.ok_or_else(|| fail("no kind".into()))?,
            difficulty: difficulty.ok_or_else(|| fail("no difficulty".into()))?,
            themes,
            needs,
            map: map.to_owned(),
        };
        // A map that is no level is refused now, not when a run comes to it.
        let plain = Dressing {
            pack: Pack::Beetles,
            traps: true,
            sparse: 1,
        };
        room.fill(&plain, true, None, Rules::default(), &mut Stream::new(0))
            .map_err(|err| fail(err.to_string()))?;
        Ok(room)
    }

    /// The rows of the map, without the tables of its zones.
    fn rows(&self) -> impl Iterator<Item = &str> {
        self.map.lines().take_while(|line| !line.is_empty())
    }

    pub(crate) fn has(&self, ch: char) -> bool {
        self.rows().any(|row| row.contains(ch))
    }

    /// It has two exits.
    pub fn is_fork(&self) -> bool {
        self.has('S')
    }

    pub fn suits(&self, party: Party) -> bool {
        self.needs
            .is_none_or(|hero| party.both || party.lead == hero)
    }

    /// The level it makes once its slots are filled. Its second exit is only there where
    /// there is a choice to make.
    pub fn fill(
        &self,
        dressing: &Dressing,
        fork: bool,
        guard: Option<EnemyKind>,
        rules: Rules,
        stream: &mut Stream,
    ) -> Result<Level, LevelError> {
        let mut rewards = 0;
        // Mixed, no two in a row are alike: who comes first is drawn.
        let mut foes = stream.below(4) as usize;
        let mut text = String::with_capacity(self.map.len());
        let (map, tables) = self.map.split_once("\n\n").unwrap_or((&self.map, ""));
        for ch in map.chars() {
            text.push(match ch {
                'e' => {
                    foes += 1;
                    dressing.pack.letter(foes)
                }
                'n' => guard.map_or('.', letter),
                't' if dressing.traps => '^',
                't' => '.',
                'S' if !fork => '.',
                'r' => {
                    rewards += 1;
                    if rewards % dressing.sparse == 0 {
                        'o'
                    } else {
                        '.'
                    }
                }
                other => other,
            });
        }
        let level = Level::parse(&format!("{text}\n\n{tables}"))?;
        level.validate()?;
        Ok(level.with_rules(rules))
    }
}

/// Every room.
#[derive(Clone, Debug)]
pub struct Rooms {
    rooms: Vec<Arc<Room>>,
}

impl Rooms {
    /// The rooms shipped with the game.
    pub fn shipped() -> Rooms {
        // Proved by `every_room_loads_however_it_is_filled`.
        Rooms::from_files(&ROOMS).unwrap_or_else(|err| panic!("{err}"))
    }

    fn from_files(files: &[(&str, &str)]) -> Result<Rooms, RoomError> {
        let rooms = files
            .iter()
            .map(|(key, src)| Room::parse(key, src).map(Arc::new))
            .collect::<Result<_, _>>()?;
        Ok(Rooms { rooms })
    }

    pub fn iter(&self) -> impl Iterator<Item = &Room> {
        self.rooms.iter().map(Arc::as_ref)
    }
}

/// A monster, as the map has it.
fn letter(kind: EnemyKind) -> char {
    match kind {
        EnemyKind::Walker => 'w',
        EnemyKind::Hopper => 'h',
        EnemyKind::Bat => 'b',
        EnemyKind::Hedgehog => 's',
    }
}

/// Who waits in a room.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pack {
    Beetles,
    Jellies,
    Bats,
    Hedgehogs,
    Mixed,
}

impl Pack {
    pub const ALL: [Pack; 5] = [
        Pack::Beetles,
        Pack::Jellies,
        Pack::Bats,
        Pack::Hedgehogs,
        Pack::Mixed,
    ];

    pub fn hardness(self) -> u32 {
        match self {
            Pack::Beetles => 1,
            Pack::Jellies | Pack::Bats => 2,
            Pack::Hedgehogs | Pack::Mixed => 3,
        }
    }

    /// The level's character for the `nth` of them.
    fn letter(self, nth: usize) -> char {
        match self {
            Pack::Beetles => 'w',
            Pack::Jellies => 'h',
            Pack::Bats => 'b',
            Pack::Hedgehogs => 's',
            Pack::Mixed => ['w', 'h', 'b', 's'][nth % 4],
        }
    }
}

/// What fills the slots of a room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dressing {
    pub pack: Pack,
    pub traps: bool,
    /// One reward slot in this many holds a coin.
    pub sparse: u32,
}

/// The stages of a run, one after the other. Two kinds side by side are a choice: the
/// room before them is a fork.
type Shape = &'static [&'static [Kind]];

/// The shapes a run can take. In each, tension comes and goes: nothing hard follows a hard
/// stage without a reward, a fate room or a rest in between.
const SHAPES: [Shape; 3] = [
    &[
        &[Kind::Start],
        &[Kind::Traversal],
        &[Kind::Encounter, Kind::Fate],
        &[Kind::Reward],
        &[Kind::Traversal, Kind::Encounter],
        &[Kind::Fate],
        &[Kind::Encounter],
        &[Kind::Rest],
        &[Kind::Boss],
        &[Kind::Exit],
    ],
    &[
        &[Kind::Start],
        &[Kind::Encounter],
        &[Kind::Reward],
        &[Kind::Traversal, Kind::Fate],
        &[Kind::Encounter],
        &[Kind::Reward],
        &[Kind::Traversal],
        &[Kind::Rest],
        &[Kind::Boss],
        &[Kind::Exit],
    ],
    &[
        &[Kind::Start],
        &[Kind::Traversal],
        &[Kind::Fate],
        &[Kind::Encounter],
        &[Kind::Reward, Kind::Rest],
        &[Kind::Traversal],
        &[Kind::Encounter, Kind::Fate],
        &[Kind::Rest],
        &[Kind::Boss],
        &[Kind::Exit],
    ],
];

/// The kinds of room a fork has to exist for.
#[cfg(test)]
pub(super) fn before_a_choice() -> impl Iterator<Item = Kind> {
    let pairs = SHAPES.iter().flat_map(|shape| shape.windows(2));
    pairs
        .filter(|pair| pair[1].len() == 2)
        .flat_map(|pair| pair[0].iter().copied())
}

/// Those of `from` that are `good`, or all of them if none is.
fn prefer<'r>(from: &[&'r Arc<Room>], good: impl Fn(&Room) -> bool) -> Vec<&'r Arc<Room>> {
    let kept: Vec<_> = from.iter().copied().filter(|room| good(room)).collect();
    if kept.is_empty() {
        from.to_vec()
    } else {
        kept
    }
}

/// Chooses rooms, who is in them and what they give. It remembers what it chose, to
/// repeat itself little and to let go after something hard.
struct Director<'a> {
    rooms: &'a Rooms,
    party: Party,
    world: Stream,
    encounter: Stream,
    used: Vec<Arc<Room>>,
    /// Who may have been met last, whichever way was taken.
    last_packs: Vec<Pack>,
    /// How hard the last stage was, from 2 to 6.
    tension: u32,
}

impl Director<'_> {
    /// A room for `kind`, one not met yet if there is any. `progress` goes from 0 to 1.
    fn room(&mut self, kind: Kind, fork: bool, theme: Theme, progress: f32) -> Arc<Room> {
        let fits = |room: &&Arc<Room>| {
            room.kind == kind && room.suits(self.party) && (!fork || room.is_fork())
        };
        let all: Vec<&Arc<Room>> = self.rooms.rooms.iter().filter(fits).collect();
        let fresh = prefer(&all, |room| !self.used.iter().any(|u| u.key == room.key));
        let themed = prefer(&fresh, |room| room.themes.contains(&theme));
        let wanted = 1.0 + progress * (MAX_DIFFICULTY - 1) as f32;
        let outcomes = (0..themed.len())
            .map(|i| {
                let off = (themed[i].difficulty as f32 - wanted).abs();
                (i, (4.0 - 2.0 * off).max(1.0).round() as u32)
            })
            .collect();
        // Proved by `every_kind_has_rooms_for_everybody`.
        let table = Table::new(outcomes).unwrap_or_else(|| panic!("no {} room", kind.name()));
        let room = Arc::clone(themed[table.draw(&mut self.world)]);
        self.used.push(Arc::clone(&room));
        room
    }

    /// What fills the slots of `room`.
    fn dress(&mut self, room: &Room) -> Dressing {
        let tense = self.tension >= 5;
        // Alone, nobody is mixed.
        let alone = room
            .rows()
            .flat_map(str::chars)
            .filter(|ch| *ch == 'e')
            .count()
            < 2;
        let outcomes = Pack::ALL
            .into_iter()
            .filter(|pack| !alone || *pack != Pack::Mixed)
            // Never the same twice in a row.
            .filter(|pack| !self.last_packs.contains(pack))
            .map(|pack| {
                let easy = 4 - pack.hardness();
                (pack, if tense { easy * 3 } else { easy + 2 })
            })
            .collect();
        let table = Table::new(outcomes).expect("weights are at least 1");
        let pack = table.draw(&mut self.encounter);
        let traps = self.encounter.below(3) < if tense { 1 } else { 2 };
        let sparse = if tense {
            1
        } else {
            1 + self.encounter.below(2)
        };
        Dressing {
            pack,
            traps,
            sparse,
        }
    }

    fn tension_of(room: &Room, dressing: &Dressing) -> u32 {
        let who = if room.has('e') {
            dressing.pack.hardness()
        } else {
            1
        };
        room.difficulty + who
    }
}

/// A room of a plan, ready to be entered.
#[derive(Clone, Debug)]
pub struct Node {
    pub room: Arc<Room>,
    pub dressing: Dressing,
    pub level: Arc<Level>,
    pub stage: usize,
    /// Of the world played in it.
    pub seed: u64,
    /// Where its goal leads, then its second exit. Empty at the end of the run.
    pub next: Vec<usize>,
}

/// A whole run, drawn before it starts.
#[derive(Clone, Debug)]
pub struct Plan {
    pub seed: u64,
    pub party: Party,
    /// In the order of the stages; a run starts in the first.
    pub nodes: Vec<Node>,
}

impl Plan {
    pub fn draw(rooms: &Rooms, seed: u64, party: Party) -> Plan {
        let streams = Streams::new(seed);
        let mut director = Director {
            rooms,
            party,
            world: streams.world,
            encounter: streams.encounter,
            used: Vec::new(),
            last_packs: Vec::new(),
            tension: 2,
        };
        let shape = SHAPES[director.world.below(SHAPES.len() as u32) as usize];
        let themes = [Theme::Meadow, Theme::Cave, Theme::Glacier];
        let first = director.world.below(3) as usize;
        let second = (first + 1 + director.world.below(2) as usize) % 3;
        let mut nodes: Vec<Node> = Vec::new();
        for (stage, kinds) in shape.iter().enumerate() {
            let after = nodes.len() + kinds.len();
            let following = shape.get(stage + 1).map_or(0, |kinds| kinds.len());
            let theme = themes[if stage * 2 < shape.len() {
                first
            } else {
                second
            }];
            let progress = stage as f32 / (shape.len() - 1) as f32;
            let (mut tension, mut eased) = (0, false);
            let mut packs = Vec::new();
            for kind in *kinds {
                let room = director.room(*kind, following == 2, theme, progress);
                let dressing = director.dress(&room);
                tension = tension.max(Director::tension_of(&room, &dressing));
                eased |= ['e', 't', 'r'].iter().any(|slot| room.has(*slot));
                if room.has('e') {
                    packs.push(dressing.pack);
                } else {
                    packs.extend(&director.last_packs);
                }
                let fork = following == 2;
                let rules = Rules {
                    theme,
                    adaptive: true,
                    ..Rules::default()
                };
                // Proved by `every_room_loads_however_it_is_filled`.
                let level = room
                    .fill(&dressing, fork, None, rules, &mut director.encounter)
                    .unwrap_or_else(|err| panic!("rooms/{}.txt: {err}", room.key));
                let next = match following {
                    0 => Vec::new(),
                    2 => vec![after, after + 1],
                    _ => vec![after],
                };
                nodes.push(Node {
                    level: Arc::new(level),
                    dressing,
                    stage,
                    // Of its own, whatever is drawn in the rooms before.
                    seed: seed ^ (nodes.len() as u64 + 1).wrapping_mul(0xd6e8_feb8_6659_fd93),
                    next,
                    room,
                });
            }
            // Nothing in these rooms could be kinder: the next ones owe it.
            if eased || tension > director.tension {
                director.tension = tension;
            }
            director.last_packs = packs;
        }
        Plan { seed, party, nodes }
    }

    /// Checks what every run owes its player, without playing it. Says what is wrong.
    pub fn check(&self) -> Result<(), String> {
        let count = self.nodes.len();
        let mut reached = vec![false; count];
        if let Some(first) = reached.first_mut() {
            *first = true;
        }
        for (i, node) in self.nodes.iter().enumerate() {
            let fail = |why: &str| {
                Err(format!(
                    "seed {}: room {i}, {}: {why}",
                    self.seed, node.room.key
                ))
            };
            if !reached[i] {
                return fail("nothing leads there");
            }
            if !node.room.suits(self.party) {
                return fail("it needs a hero who is not there");
            }
            if !node.room.themes.contains(&node.level.rules().theme) {
                return fail("it is not made for this theme");
            }
            let exits = 1 + usize::from(node.level.secret_cell().is_some());
            let last = i + 1 == count;
            if last != (node.room.kind == Kind::Exit) || last != node.next.is_empty() {
                return fail("only the last room is the end");
            }
            if !last && node.next.len() != exits {
                return fail("an exit leads nowhere");
            }
            if let Err(err) = node.level.validate() {
                return fail(&err.to_string());
            }
            for &to in &node.next {
                // Only onwards: every way ends at the last room.
                match self.nodes.get(to) {
                    Some(next) if next.stage == node.stage + 1 => reached[to] = true,
                    _ => return fail("an exit does not lead to the next stage"),
                }
            }
        }
        match self.nodes.first().map(|node| node.room.kind) {
            Some(Kind::Start) => Ok(()),
            _ => Err(format!("seed {}: no start", self.seed)),
        }
    }

    pub fn stages(&self) -> usize {
        self.nodes.last().map_or(0, |node| node.stage + 1)
    }
}

/// A run being played.
#[derive(Clone, Debug)]
pub struct Run {
    plan: Plan,
    /// As it is now: who leads may have changed.
    party: Party,
    /// One player's own, whose boss may be a nemesis. Otherwise a seed is the same run for
    /// everybody.
    own: bool,
    /// The boss of this room, if falls made one.
    nemesis: Option<Nemesis>,
    at: usize,
    carry: Carry,
    habits: Habits,
    /// Rooms crossed.
    crossed: usize,
    /// Steps played in the rooms left behind.
    ticks: u64,
    won: bool,
}

impl Run {
    pub fn new(plan: Plan, own: bool) -> Run {
        Run {
            party: plan.party,
            plan,
            own,
            nemesis: None,
            at: 0,
            carry: Carry::default(),
            habits: Habits::UNKNOWN,
            crossed: 0,
            ticks: 0,
            won: false,
        }
    }

    /// All of it but the rooms, which its seed and party draw, for
    /// [`super::Game::state_hash`].
    pub(super) fn state(&self) -> impl std::fmt::Debug + '_ {
        let Run {
            plan,
            party,
            own,
            nemesis,
            at,
            carry,
            habits,
            crossed,
            ticks,
            won,
        } = self;
        let drawn = (plan.seed, plan.party, own);
        let so_far = (at, carry, habits, crossed, ticks, won);
        (drawn, party, nemesis, so_far)
    }

    /// The same run from its start.
    pub fn again(&self) -> Run {
        Run::new(self.plan.clone(), self.own)
    }

    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The room being played.
    pub fn node(&self) -> &Node {
        &self.plan.nodes[self.at]
    }

    /// Whether it is one player's own, and not that of a seed everybody shares.
    pub fn is_own(&self) -> bool {
        self.own
    }

    /// This room's boss, if it is a nemesis.
    pub fn nemesis(&self) -> Option<&Nemesis> {
        self.nemesis.as_ref()
    }

    /// Who waits in this room, before it is entered: in a boss room of one's own run, the
    /// nemesis `falls` make now.
    pub(crate) fn expect(&mut self, falls: &[Fall]) {
        self.nemesis = None;
        if self.own && self.node().room.kind == Kind::Boss {
            let boss = self.node().level.boss_spawn();
            self.nemesis = boss.and_then(|boss| Nemesis::of(boss.kind, falls));
            let guard = self.nemesis.as_ref().and_then(Nemesis::guard);
            let node = &mut self.plan.nodes[self.at];
            // Nothing in a boss room is drawn, and a guard fits in each. Proved by
            // `every_room_loads_however_it_is_filled`.
            let (rules, stream) = (node.level.rules(), &mut Stream::new(0));
            let level = node
                .room
                .fill(&node.dressing, false, guard, rules, stream)
                .unwrap_or_else(|err| panic!("rooms/{}.txt: {err}", node.room.key));
            node.level = Arc::new(level);
        }
    }

    /// The life just lost in `world`, this room's.
    pub(crate) fn fall(&self, world: &World) -> Option<Fall> {
        Some(Fall::new(
            world.fell_to()?,
            &self.node().room.name,
            world.life(),
        ))
    }

    /// What waits behind an exit of this room.
    pub fn behind(&self, exit: Exit) -> Option<Kind> {
        let way = match exit {
            Exit::Goal => 0,
            Exit::Secret => 1,
        };
        let to = *self.node().next.get(way)?;
        Some(self.plan.nodes[to].room.kind)
    }

    pub fn crossed(&self) -> usize {
        self.crossed
    }

    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    /// It went all the way out.
    pub fn won(&self) -> bool {
        self.won
    }

    /// The world of this room.
    pub fn enter(&self) -> World {
        let node = self.node();
        let habits = match self.nemesis() {
            Some(nemesis) => nemesis.expects(self.habits),
            None => self.habits,
        };
        World::enter(Arc::clone(&node.level), self.party, self.carry)
            .with_seed(node.seed)
            .with_habits(habits)
    }

    /// `world`, this room's, is over. Whether there is another room to enter.
    pub(crate) fn leave(&mut self, world: &World) -> bool {
        self.ticks += world.tick();
        let Some(exit) = world.exit() else {
            return false;
        };
        self.crossed += 1;
        self.carry = world.carry();
        self.party.lead = world.player().character();
        if self.nemesis().is_none() {
            self.habits = *world.habits();
        }
        let way = usize::from(exit == Exit::Secret);
        match self.node().next.get(way) {
            Some(&to) => {
                self.at = to;
                true
            }
            None => {
                self.won = true;
                false
            }
        }
    }
}
