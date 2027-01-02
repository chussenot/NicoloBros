//! The nemesis: the boss of a fate run, made of the way you lost before.
//!
//! Every life lost in a run leaves a [`Fall`] in the save: what did it, where, and your
//! way of meeting attacks then. Once there are [`FALLS_NEEDED`], the boss of your next run is a [`Nemesis`]:
//! the same boss, with a name, and with traits that each come from those falls. Beat it, and
//! it forgets them.
//!
//! A trait never adds a hit, hurries an attack or shortens a warning. It is an expectation the
//! boss starts the fight with (see [`super::habits`]), which fades as it watches you play
//! otherwise, or one ordinary monster at its side.

use serde::{Deserialize, Deserializer, Serialize};

use super::boss::BossKind;
use super::enemy::EnemyKind;
use super::habits::{Habits, Tally};

/// Falls remembered: the last ones.
pub const HISTORY: usize = 20;
/// Falls it takes to make a nemesis.
pub const FALLS_NEEDED: usize = 3;
/// Times the same kind of monster must have won for the nemesis to bring one.
pub const GUARD_FALLS: usize = 2;
/// Steps under attack (2 s), and attacks of a boss, it takes to speak of a habit at all.
const SEEN_NEEDED: u64 = 240;
const READY_NEEDED: u64 = 5;
/// No room has a longer name, in bytes.
pub(crate) const ROOM_NAME: usize = 40;
/// What share of them, in percent, makes a habit strong, or weak.
const OFTEN: u32 = 60;
const SELDOM: u32 = 25;
/// What a nemesis expects of a strong habit, and of a weak one.
const SURE: f32 = 0.9;
const HARDLY: f32 = 0.1;

/// What took a life.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Foe {
    Beetle,
    Jelly,
    Bat,
    Hedgehog,
    BeetleKing,
    BatQueen,
    SpineKing,
    Spikes,
    Pit,
    Time,
}

impl From<EnemyKind> for Foe {
    fn from(kind: EnemyKind) -> Foe {
        match kind {
            EnemyKind::Walker => Foe::Beetle,
            EnemyKind::Hopper => Foe::Jelly,
            EnemyKind::Bat => Foe::Bat,
            EnemyKind::Hedgehog => Foe::Hedgehog,
        }
    }
}

impl From<BossKind> for Foe {
    fn from(kind: BossKind) -> Foe {
        match kind {
            BossKind::Beetle => Foe::BeetleKing,
            BossKind::Bat => Foe::BatQueen,
            BossKind::Hedgehog => Foe::SpineKing,
        }
    }
}

impl Foe {
    /// The monster it is, if it is one that could stand beside a boss.
    fn monster(self) -> Option<EnemyKind> {
        match self {
            Foe::Beetle => Some(EnemyKind::Walker),
            Foe::Jelly => Some(EnemyKind::Hopper),
            Foe::Bat => Some(EnemyKind::Bat),
            Foe::Hedgehog => Some(EnemyKind::Hedgehog),
            _ => None,
        }
    }

    /// As in "you fell to ...".
    pub fn name(self) -> &'static str {
        match self {
            Foe::Beetle => "a beetle",
            Foe::Jelly => "a jelly",
            Foe::Bat => "a bat",
            Foe::Hedgehog => "a hedgehog",
            Foe::BeetleKing => "the beetle king",
            Foe::BatQueen => "the bat queen",
            Foe::SpineKing => "the king of spines",
            Foe::Spikes => "spikes",
            Foe::Pit => "a pit",
            Foe::Time => "the clock",
        }
    }
}

/// A life lost in a fate run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fall {
    pub to: Foe,
    /// The name of the room.
    pub room: String,
    /// Steps of that life, in that room, under attack in sight, and how many in the air.
    pub seen: u32,
    pub air: u32,
    /// Times a boss looked ready to attack somebody who can dash, and how many with the dash
    /// spent.
    pub ready: u32,
    pub dash: u32,
}

impl Fall {
    /// Whether the game could have written it.
    fn is_possible(&self) -> bool {
        let name = 1..=ROOM_NAME;
        name.contains(&self.room.len())
            && !self.room.contains(char::is_control)
            && self.air <= self.seen
            && self.dash <= self.ready
    }

    pub(crate) fn new(to: Foe, room: &str, life: Tally) -> Fall {
        Fall {
            to,
            room: room.to_owned(),
            seen: life.seen,
            air: life.air,
            ready: life.ready,
            dash: life.dash,
        }
    }
}

/// The falls of a save, at most [`HISTORY`]. One that makes no sense is left out: it is not
/// worth the rest of the save.
pub(crate) fn falls<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<Fall>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Maybe<T> {
        Sense(T),
        Nonsense(serde::de::IgnoredAny),
    }
    impl<T> Maybe<T> {
        fn sense(self) -> Option<T> {
            match self {
                Maybe::Sense(it) => Some(it),
                Maybe::Nonsense(_) => None,
            }
        }
    }
    let entries = Maybe::<Vec<Maybe<Fall>>>::deserialize(from)?.sense();
    let mut falls: Vec<Fall> = entries
        .into_iter()
        .flatten()
        .filter_map(Maybe::sense)
        .filter(Fall::is_possible)
        .collect();
    falls.drain(..falls.len().saturating_sub(HISTORY));
    Ok(falls)
}

/// What sets a nemesis apart. Each says what it was made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trait {
    /// Feints more, as only the beetle king does: under attack, you were in the air this much of the time, in percent.
    Sly { air: u32 },
    /// Feints less: you were hardly ever in the air.
    Blunt { air: u32 },
    /// Holds more attacks back: your dash was spent before this many of a boss's, in percent.
    Patient { dash: u32 },
    /// Brings the monster that won this many times.
    Guarded { by: EnemyKind, times: usize },
}

/// The boss of a run, after enough falls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nemesis {
    kind: BossKind,
    traits: Vec<Trait>,
    /// The latest fall.
    last: Fall,
}

impl Nemesis {
    /// The boss of this `kind` made of `falls`, oldest first; `None` while there are too few.
    pub fn of(kind: BossKind, falls: &[Fall]) -> Option<Nemesis> {
        let last = falls.last().filter(|_| falls.len() >= FALLS_NEEDED)?;
        let sum = |part: fn(&Fall) -> u32| falls.iter().map(|f| u64::from(part(f))).sum::<u64>();
        // Of all there was, whatever life it was in. `None` of too little to tell.
        let share = |part: u64, all: u64, needed: u64| {
            (all >= needed).then(|| (part * 100 / all).min(100) as u32)
        };
        let air = share(sum(|f| f.air), sum(|f| f.seen), SEEN_NEEDED);
        let dash = share(sum(|f| f.dash), sum(|f| f.ready), READY_NEEDED);
        let mut traits = Vec::new();
        // Only who feints has a use for it.
        match air.filter(|_| kind == BossKind::Beetle) {
            Some(air) if air >= OFTEN => traits.push(Trait::Sly { air }),
            Some(air) if air <= SELDOM => traits.push(Trait::Blunt { air }),
            _ => {}
        }
        if let Some(dash) = dash.filter(|dash| *dash >= OFTEN) {
            traits.push(Trait::Patient { dash });
        }
        let times = |foe: Foe| falls.iter().filter(|fall| fall.to == foe).count();
        // The one that won most, and the latest of those.
        let worst = falls.iter().filter_map(|fall| {
            let by = fall.to.monster()?;
            Some((times(fall.to), by))
        });
        let worst = worst.max_by_key(|(times, _)| *times);
        if let Some((times, by)) = worst.filter(|(times, _)| *times >= GUARD_FALLS) {
            traits.push(Trait::Guarded { by, times });
        }
        Some(Nemesis {
            kind,
            traits,
            last: last.clone(),
        })
    }

    pub fn kind(&self) -> BossKind {
        self.kind
    }

    /// At most three.
    pub fn traits(&self) -> &[Trait] {
        &self.traits
    }

    /// What it expects, in place of what the run has shown so far.
    pub(crate) fn expects(&self, seen: Habits) -> Habits {
        let mut habits = seen;
        for what in &self.traits {
            match what {
                Trait::Sly { .. } => habits.air = SURE,
                Trait::Blunt { .. } => habits.air = HARDLY,
                Trait::Patient { .. } => habits.dash = SURE,
                Trait::Guarded { .. } => {}
            }
        }
        habits
    }

    /// The monster at its side.
    pub fn guard(&self) -> Option<EnemyKind> {
        self.traits.iter().find_map(|what| match what {
            Trait::Guarded { by, .. } => Some(*by),
            _ => None,
        })
    }

    pub fn name(&self) -> String {
        let name = match self.kind {
            BossKind::Beetle => "Grudge",
            BossKind::Bat => "Vesper",
            BossKind::Hedgehog => "Bramble",
        };
        let what = match self.traits.first() {
            Some(Trait::Sly { .. }) => "the sly",
            Some(Trait::Blunt { .. }) => "the blunt",
            Some(Trait::Patient { .. }) => "the patient",
            Some(Trait::Guarded { .. }) => "the guarded",
            None => "who remembers",
        };
        format!("{name} {what}")
    }

    /// What it has to say before the fight: only things that happened.
    pub fn lines(&self) -> Vec<String> {
        let Fall { to, room, .. } = &self.last;
        let about = |what: &Trait| match what {
            Trait::Sly { air } => {
                format!("Under attack, in the air {air}% of the time. I let you land first.")
            }
            Trait::Blunt { air } => {
                format!("Under attack, in the air only {air}% of the time. No need for tricks.")
            }
            Trait::Patient { dash } => {
                format!("Your dash was gone before {dash}% of a boss's attacks. I can wait.")
            }
            Trait::Guarded { by, times } => {
                let who = Foe::from(*by).name();
                format!("You fell to {who} {times} times. I brought one.")
            }
        };
        std::iter::once(format!("Last time: {}, in {room}.", to.name()))
            .chain(self.traits.iter().map(about))
            .collect()
    }
}
