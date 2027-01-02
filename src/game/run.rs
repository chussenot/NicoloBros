//! The rooms of fate runs, made by hand.
//!
//! A room is a file of `rooms/`: a level (see [`super::level`]) under a few lines that
//! say what it is for. Three characters are slots, which a [`Dressing`] fills: `e` an
//! opponent, `t` a trap, `r` a reward. A second exit `S` makes a fork of it.

use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;

use super::chance::Stream;
use super::level::{Level, LevelError, Rules, Theme};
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
const ROOMS: [(&str, &str); 20] = files! {
    "threshold"
    "stepping-planks" "springboard" "ferry" "fork"
    "patrol" "pens" "islands" "steps" "two-storeys"
    "treasury" "attic" "cellar"
    "wager" "doubt"
    "camp" "spring-garden"
    "king" "queen"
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
        room.fill(&plain, true, Rules::default(), &mut Stream::new(0))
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
        rules: Rules,
        stream: &mut Stream,
    ) -> Result<Level, LevelError> {
        let mut rewards = 0;
        let mut text = String::with_capacity(self.map.len());
        let (map, tables) = self.map.split_once("\n\n").unwrap_or((&self.map, ""));
        for ch in map.chars() {
            text.push(match ch {
                'e' => dressing.pack.draw(stream),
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

    /// The level's character for one of them.
    fn draw(self, stream: &mut Stream) -> char {
        match self {
            Pack::Beetles => 'w',
            Pack::Jellies => 'h',
            Pack::Bats => 'b',
            Pack::Hedgehogs => 's',
            Pack::Mixed => ['w', 'h', 'b', 's'][stream.below(4) as usize],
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
