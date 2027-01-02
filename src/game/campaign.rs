//! Every world of the game, read from the `worlds/` folder.
//!
//! `build.rs` embeds each folder of `worlds/` in name order, so a new world is
//! a new folder and no code. Each holds `world.toml` (the settings below),
//! `map.txt` (see [`super::overworld`]) and one `<id>.txt` per level (see
//! [`super::level`]). `docs/worlds.md` is the guide for writing one.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use serde::Deserialize;

use super::level::{Level, Rules, Theme};
use super::overworld::{Edge, NodeKind, Overworld};
use super::world::TIME_LIMIT_SECS;

/// One embedded folder: its name, `world.toml`, `map.txt`, and the level maps
/// by file stem.
pub struct WorldFiles {
    pub folder: &'static str,
    pub config: &'static str,
    pub map: &'static str,
    pub levels: &'static [(&'static str, &'static str)],
}

include!(concat!(env!("OUT_DIR"), "/worlds.rs"));

/// `world.toml`, as written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WorldConfig {
    name: String,
    theme: Theme,
    /// By level id: `[levels.1]`, `[levels.star]`.
    levels: BTreeMap<String, LevelConfig>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LevelConfig {
    name: String,
    /// Seconds on the clock.
    #[serde(default = "default_time")]
    time: u32,
    /// Multiplies how fast enemies walk and fly.
    #[serde(default = "default_speed")]
    enemy_speed: f32,
    /// The zones and the bets in the map are decided by chance: see `fate.rs`.
    #[serde(default)]
    fate: Switch,
    /// Opponents learn the party's habits: see `habits.rs`.
    #[serde(default)]
    adaptive: Switch,
}

/// Whether a level has a part that changes how it plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Switch {
    #[default]
    Off,
    /// For whoever asks: see [`Campaign::shipped_with`].
    Option,
    On,
}

impl Switch {
    fn is_on(self, options: bool) -> bool {
        self == Switch::On || (self == Switch::Option && options)
    }
}

fn default_time() -> u32 {
    TIME_LIMIT_SECS
}

fn default_speed() -> f32 {
    1.0
}

/// A level of a world.
#[derive(Clone, Debug)]
pub struct LevelDef {
    /// The id on the map: `"1"`, `"star"`.
    pub id: String,
    /// What the save file calls it: `"1-meadow/2"`.
    pub key: String,
    pub name: String,
    pub level: Arc<Level>,
}

/// A world: its map and its levels.
#[derive(Clone, Debug)]
pub struct WorldDef {
    /// The folder's name, which the save file uses.
    pub key: String,
    pub name: String,
    pub theme: Theme,
    pub map: Overworld,
    pub levels: Vec<LevelDef>,
}

impl WorldDef {
    pub fn level(&self, id: &str) -> Option<&LevelDef> {
        self.levels.iter().find(|l| l.id == id)
    }
}

/// A world that does not load: which file, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CampaignError {
    pub file: String,
    pub why: String,
}

impl fmt::Display for CampaignError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.file, self.why)
    }
}

impl std::error::Error for CampaignError {}

/// Every world, in order.
#[derive(Clone, Debug)]
pub struct Campaign {
    pub worlds: Vec<WorldDef>,
}

impl Campaign {
    /// The worlds shipped with the game.
    pub fn shipped() -> Campaign {
        // Proved by `the_shipped_worlds_load`.
        Campaign::shipped_with(false)
    }

    /// The same, with everything `world.toml` has as an `"option"` if `options`: fate, and
    /// opponents who learn.
    pub fn shipped_with(options: bool) -> Campaign {
        // Proved by `the_shipped_worlds_load` and the tests of the options.
        Campaign::load(WORLDS, options).unwrap_or_else(|err| panic!("worlds/{err}"))
    }

    pub fn from_files(files: &[WorldFiles]) -> Result<Campaign, CampaignError> {
        Campaign::load(files, false)
    }

    fn load(files: &[WorldFiles], options: bool) -> Result<Campaign, CampaignError> {
        let worlds: Vec<WorldDef> = files
            .iter()
            .map(|world| load_world(world, options))
            .collect::<Result<_, _>>()?;
        for (world, next) in worlds.iter().zip(worlds.iter().skip(1)) {
            if world.map.find(&NodeKind::Exit).is_none() {
                return Err(CampaignError {
                    file: format!("{}/map.txt", world.key),
                    why: format!("no exit `>`, so {} cannot be reached", next.key),
                });
            }
        }
        Ok(Campaign { worlds })
    }

    /// The indices of world and level named `W-L`: `"1-2"`, `"3-star"`.
    pub fn find(&self, name: &str) -> Option<(usize, usize)> {
        let (world, id) = name.split_once('-')?;
        let w = world.parse::<usize>().ok()?.checked_sub(1)?;
        let l = self.worlds.get(w)?.levels.iter().position(|l| l.id == id)?;
        Some((w, l))
    }
}

fn load_world(files: &WorldFiles, options: bool) -> Result<WorldDef, CampaignError> {
    let fail = |file: &str, why: String| CampaignError {
        file: format!("{}/{file}", files.folder),
        why,
    };
    let config: WorldConfig =
        toml::from_str(files.config).map_err(|e| fail("world.toml", e.to_string()))?;
    let map = Overworld::parse(files.map).map_err(|e| fail("map.txt", e.to_string()))?;

    for node in map.nodes() {
        if let NodeKind::Level(id) = &node.kind {
            if !config.levels.contains_key(id) {
                return Err(fail("map.txt", format!("level {id} is not in world.toml")));
            }
        }
    }
    for (stem, _) in files.levels {
        if !config.levels.contains_key(*stem) {
            return Err(fail(
                &format!("{stem}.txt"),
                "this level is not in world.toml".into(),
            ));
        }
    }
    let mut levels = Vec::new();
    for (id, settings) in &config.levels {
        let file = format!("{id}.txt");
        if map.find(&NodeKind::Level(id.clone())).is_none() {
            return Err(fail("world.toml", format!("level {id} is not on map.txt")));
        }
        if settings.time == 0 || !(0.1..=5.0).contains(&settings.enemy_speed) {
            return Err(fail(
                "world.toml",
                format!("level {id}: time must be above 0, and enemy_speed from 0.1 to 5"),
            ));
        }
        let (_, src) = files
            .levels
            .iter()
            .find(|(stem, _)| stem == id)
            .ok_or_else(|| fail(&file, "the file is missing".into()))?;
        let level = Level::parse(src)
            .and_then(|level| level.validate().map(|()| level))
            .map_err(|e| fail(&file, e.to_string()))?;
        let level = match settings.fate.is_on(options) {
            true => level,
            false => level.without_fate(),
        };
        levels.push(LevelDef {
            key: format!("{}/{id}", files.folder),
            name: settings.name.clone(),
            level: Arc::new(level.with_rules(Rules {
                time_secs: settings.time,
                enemy_speed: settings.enemy_speed,
                adaptive: settings.adaptive.is_on(options),
                theme: config.theme,
            })),
            id: id.clone(),
        });
    }
    // A secret exit and the path it opens come together.
    for edge in map.edges().iter().filter(|e| e.secret) {
        let has_exit = |node: usize| match &map.nodes()[node].kind {
            NodeKind::Level(id) => levels
                .iter()
                .any(|l| l.id == *id && l.level.secret_cell().is_some()),
            _ => false,
        };
        if !edge.ends.iter().any(|n| has_exit(*n)) {
            return Err(fail(
                "map.txt",
                "a secret path touches no level with a secret exit `S`".into(),
            ));
        }
    }
    for level in levels.iter().filter(|l| l.level.secret_cell().is_some()) {
        let node = map.find(&NodeKind::Level(level.id.clone()));
        let leads_on = |e: &Edge| e.secret && node.is_some_and(|n| e.ends.contains(&n));
        if !map.edges().iter().any(leads_on) {
            return Err(fail(
                "map.txt",
                format!(
                    "level {} has a secret exit, but no secret path `:`",
                    level.id
                ),
            ));
        }
    }
    Ok(WorldDef {
        key: files.folder.to_owned(),
        name: config.name,
        theme: config.theme,
        map,
        levels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL: &str = "P.C.G\n#####";
    const CONFIG: &str = "
name = \"Test\"
theme = \"cave\"
[levels.1]
name = \"One\"
time = 90
enemy_speed = 1.5
adaptive = \"on\"
";

    fn load(files: WorldFiles) -> Result<Campaign, CampaignError> {
        Campaign::from_files(&[files])
    }

    fn files() -> WorldFiles {
        WorldFiles {
            folder: "t",
            config: CONFIG,
            map: "<-1->",
            levels: &[("1", LEVEL)],
        }
    }

    #[test]
    fn the_shipped_worlds_load() {
        let campaign = Campaign::shipped();
        assert!(campaign.worlds.len() >= 3);
        for world in &campaign.worlds {
            assert!(world.levels.len() >= 4, "{}", world.name);
            let bosses = world
                .levels
                .iter()
                .filter(|l| l.level.boss_spawn().is_some());
            assert_eq!(bosses.count(), 1, "{}", world.name);
            let secrets = world
                .levels
                .iter()
                .filter(|l| l.level.secret_cell().is_some());
            assert_eq!(secrets.count(), 1, "{}", world.name);
        }
        assert_eq!(campaign.find("1-2"), Some((0, 1)));
        assert_eq!(campaign.find("2-star"), Some((1, 3)));
        assert_eq!(campaign.find("99-1"), None);
        assert_eq!(campaign.find("0-1"), None);
    }

    #[test]
    fn a_world_nothing_leads_to_is_refused() {
        let closed = || WorldFiles {
            map: "<-1",
            ..files()
        };
        assert!(
            Campaign::from_files(&[files(), closed()]).is_ok(),
            "the last"
        );
        let err = Campaign::from_files(&[closed(), files()]).unwrap_err();
        assert!(err.to_string().contains("cannot be reached"), "{err}");
    }

    #[test]
    fn a_secret_exit_needs_a_secret_path() {
        let err = load(WorldFiles {
            levels: &[("1", "P.CSG\n#####")],
            ..files()
        })
        .unwrap_err();
        assert!(err.to_string().contains("no secret path"), "{err}");
    }

    #[test]
    fn settings_reach_the_level() {
        let campaign = load(files()).unwrap();
        let rules = campaign.worlds[0].levels[0].level.rules();
        assert_eq!(rules.time_secs, 90);
        assert_eq!(rules.enemy_speed, 1.5);
        assert!(rules.adaptive);
        assert_eq!(rules.theme, Theme::Cave);
    }

    #[test]
    fn a_broken_world_names_the_file_and_the_reason() {
        let fails = |f: WorldFiles, file: &str, why: &str| {
            let err = load(f).unwrap_err();
            assert_eq!(err.file, format!("t/{file}"), "{err}");
            assert!(err.why.contains(why), "{err}");
        };
        fails(
            WorldFiles {
                map: "<-1-2",
                ..files()
            },
            "map.txt",
            "level 2",
        );
        fails(
            WorldFiles {
                levels: &[],
                ..files()
            },
            "1.txt",
            "missing",
        );
        fails(
            WorldFiles {
                levels: &[("1", LEVEL), ("7", LEVEL)],
                ..files()
            },
            "7.txt",
            "not in world.toml",
        );
        fails(
            WorldFiles {
                levels: &[("1", "P..\n###")],
                ..files()
            },
            "1.txt",
            "no goal",
        );
        fails(
            WorldFiles {
                map: "<-1:>",
                ..files()
            },
            "map.txt",
            "secret",
        );
        fails(
            WorldFiles {
                config: "name = \"Test\"\ntheme = \"lava\"\n[levels]",
                ..files()
            },
            "world.toml",
            "lava",
        );
    }
}
