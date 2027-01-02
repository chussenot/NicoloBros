//! How a game starts: everything a [`Game`] depends on before its first step. The window
//! starts its game from a [`Setup`] and so does the replay of a recorded session, so the two
//! cannot start differently.

use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::{lab, Campaign, Game, Input, Party, Progress};

/// How a run, or play, begins from the title screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Begin {
    /// Not at once: the title screen waits.
    #[default]
    Title,
    /// As if start were pressed: the map, or the only level there is.
    Enter,
    /// In this level of this world (indices, as [`Campaign::find`] gives them).
    Level(usize, usize),
    /// The fate run of this seed, the same for everybody.
    Run(u64),
    /// The fate run of this seed, where this player's nemesis may wait.
    OwnRun(u64),
}

impl fmt::Display for Begin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Begin::Title => write!(f, "title"),
            Begin::Enter => write!(f, "enter"),
            Begin::Level(world, level) => write!(f, "level {world} {level}"),
            Begin::Run(seed) => write!(f, "run {seed}"),
            Begin::OwnRun(seed) => write!(f, "own-run {seed}"),
        }
    }
}

impl FromStr for Begin {
    type Err = String;

    fn from_str(text: &str) -> Result<Begin, String> {
        let words: Vec<&str> = text.split(' ').collect();
        let begin = match words[..] {
            ["title"] => Some(Begin::Title),
            ["enter"] => Some(Begin::Enter),
            ["level", world, level] => world
                .parse()
                .ok()
                .zip(level.parse().ok())
                .map(|(world, level)| Begin::Level(world, level)),
            ["run", seed] => seed.parse().ok().map(Begin::Run),
            ["own-run", seed] => seed.parse().ok().map(Begin::OwnRun),
            _ => None,
        };
        begin.ok_or_else(|| format!("not a way to begin: {text:?}"))
    }
}

/// Everything a game depends on before its first step.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Setup {
    /// The campaign has fate and opponents who learn where it has them as an option.
    pub fate: bool,
    /// The room outside the campaign that is played instead of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lab: Option<String>,
    /// The chance of the next level entered.
    #[serde(with = "as_text")]
    pub seed: u64,
    #[serde(with = "as_text")]
    pub begin: Begin,
    pub party: Party,
    /// What the save held.
    pub progress: Progress,
}

impl Setup {
    /// Whether the campaign has the level it begins in: another version may not.
    pub fn is_known(&self) -> bool {
        let Begin::Level(world, level) = self.begin else {
            return true;
        };
        let campaign = Campaign::shipped_with(self.fate);
        let world = campaign.worlds.get(world);
        world.is_some_and(|world| level < world.levels.len())
    }

    /// The game, begun. A lab nobody knows is the campaign.
    pub fn game(&self) -> Game {
        let mut game = match self.lab.as_deref().and_then(lab::find) {
            Some(level) => Game::with_level(level),
            None => {
                let campaign = Campaign::shipped_with(self.fate);
                Game::campaign(Arc::new(campaign), self.progress.clone())
            }
        };
        game.set_seed(self.seed);
        game.set_party(self.party);
        game.begin(self.begin);
        game
    }
}

impl Game {
    /// Begins from the title screen; on any other, nothing happens.
    pub fn begin(&mut self, begin: Begin) {
        if self.screen() != super::Screen::Title {
            return;
        }
        match begin {
            Begin::Title => {}
            Begin::Enter => {
                self.step(&Input {
                    start_pressed: true,
                    ..Input::default()
                });
                self.drain_events();
            }
            Begin::Level(world, level) => self.play_level(world, level),
            Begin::Run(seed) => self.start_run(seed),
            Begin::OwnRun(seed) => self.start_own_run(seed),
        }
    }
}

/// A value as the text it prints: TOML has no number as large as a seed can be.
mod as_text {
    use serde::{de::Error, Deserialize, Deserializer, Serializer};

    pub fn serialize<T: std::fmt::Display, S: Serializer>(
        value: &T,
        to: S,
    ) -> Result<S::Ok, S::Error> {
        to.collect_str(value)
    }

    pub fn deserialize<'de, T, D>(from: D) -> Result<T, D::Error>
    where
        T: std::str::FromStr<Err: std::fmt::Display>,
        D: Deserializer<'de>,
    {
        let text = String::deserialize(from)?;
        text.parse().map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_setup_is_written_and_read_back() {
        let begins = [
            Begin::Title,
            Begin::Enter,
            Begin::Level(1, 3),
            Begin::Run(u64::MAX),
            Begin::OwnRun(7),
        ];
        for begin in begins {
            let setup = Setup {
                fate: true,
                lab: Some("duo".into()),
                seed: u64::MAX,
                begin,
                ..Setup::default()
            };
            let text = toml::to_string(&setup).unwrap();
            assert_eq!(toml::from_str::<Setup>(&text), Ok(setup), "{text}");
        }
        assert!("level 1".parse::<Begin>().is_err());
        assert!("".parse::<Begin>().is_err());
    }
}
