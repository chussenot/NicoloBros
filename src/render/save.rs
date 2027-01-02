//! The save file: the player's [`Progress`] as TOML in the user's data folder.
//!
//! Nothing here can stop the game: a file that cannot be read is set aside
//! (renamed to `save.toml.bad`, never deleted) and the game starts afresh; a
//! file that cannot be written is reported once on stderr. A write goes to a
//! temporary file that then takes the save's place, so a crash halfway leaves
//! the old save whole.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use nicolo_bros::game::journey::{Archive, SAVE_VERSION};
use nicolo_bros::game::Progress;

/// `save.toml` in the folder this system keeps programs' data in. `None` when
/// the environment does not say where that is.
pub fn default_path() -> Option<PathBuf> {
    path_from(
        |name| std::env::var_os(name).map(PathBuf::from),
        std::env::consts::OS,
    )
}

fn path_from(var: impl Fn(&str) -> Option<PathBuf>, os: &str) -> Option<PathBuf> {
    // A relative folder would move with the shell's: as good as none.
    let var = |name: &str| var(name).filter(|p| p.is_absolute());
    let data = match os {
        "windows" => var("APPDATA")?,
        "macos" => var("HOME")?.join("Library/Application Support"),
        _ => var("XDG_DATA_HOME").or_else(|| Some(var("HOME")?.join(".local/share")))?,
    };
    Some(data.join("nicolo_bros").join("save.toml"))
}

/// Reads the save at `path`; a fresh [`Progress`] if there is none, or none
/// that makes sense. `None` if what is there is from a later game, or can be
/// neither read nor moved out of the way: then it must not be written over.
pub fn load(path: &Path) -> Option<Progress> {
    let why = match std::fs::read_to_string(path) {
        Ok(text) if is_from_later(&text) => {
            eprintln!(
                "nicolo_bros: the save {} is from a later game; playing without saving",
                path.display()
            );
            return None;
        }
        Ok(text) => match toml::from_str(&text) {
            Ok(progress) => return Some(progress),
            Err(err) => err.message().to_owned(),
        },
        Err(err) if err.kind() == ErrorKind::NotFound => return Some(Progress::default()),
        // Read, and not text.
        Err(err) if err.kind() == ErrorKind::InvalidData => err.to_string(),
        // Not readable, or not a file: not ours to move.
        Err(err) => {
            eprintln!(
                "nicolo_bros: cannot read the save {}: {err}; playing without saving",
                path.display()
            );
            return None;
        }
    };
    let aside = free_name(path);
    eprintln!(
        "nicolo_bros: cannot make sense of the save {}: {why}",
        path.display()
    );
    match std::fs::rename(path, &aside) {
        Ok(()) => {
            eprintln!(
                "nicolo_bros: starting a new one; the old one is now {}",
                aside.display()
            );
            Some(Progress::default())
        }
        Err(err) => {
            eprintln!("nicolo_bros: cannot set it aside: {err}; playing without saving");
            None
        }
    }
}

/// Whether its version is one this game does not know. The rest may well have a shape it
/// cannot read.
fn is_from_later(text: &str) -> bool {
    let version = toml::from_str::<toml::Table>(text)
        .ok()
        .and_then(|table| table.get("version").cloned());
    version.is_some_and(|version| {
        let known = 0..=i64::from(SAVE_VERSION);
        !version.as_integer().is_some_and(|v| known.contains(&v))
    })
}

/// `save.toml.bad`, or `.bad2` and so on: never the name of an earlier one.
fn free_name(path: &Path) -> PathBuf {
    let first = path.with_extension("toml.bad");
    let later = (2..).map(|n| path.with_extension(format!("toml.bad{n}")));
    std::iter::once(first)
        .chain(later)
        .find(|p| !p.exists())
        .expect("the numbers do not run out")
}

/// Writes `progress` to `path`, making its folder if need be.
pub fn store(path: &Path, progress: &Progress) -> std::io::Result<()> {
    let text = toml::to_string(progress).map_err(std::io::Error::other)?;
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let partial = path.with_extension("toml.new");
    std::fs::write(&partial, text)?;
    std::fs::rename(&partial, path)
}

/// Keeps the file in step with the game: writes only what changed.
pub struct Saver {
    path: PathBuf,
    last: Progress,
    failed: bool,
}

impl Saver {
    /// Writes how the fate runs went, and leaves the rest of the file as it is.
    pub fn keep_archive(&mut self, archive: &Archive) {
        let progress = Progress {
            archive: archive.clone(),
            ..self.last.clone()
        };
        self.keep(&progress);
    }

    /// `loaded` is what the file holds now.
    pub fn new(path: PathBuf, loaded: Progress) -> Self {
        Self {
            path,
            last: loaded,
            failed: false,
        }
    }

    /// Called every frame on the map and at the end of a level.
    pub fn keep(&mut self, progress: &Progress) {
        if *progress == self.last {
            return;
        }
        self.last = progress.clone();
        match store(&self.path, progress) {
            Ok(()) => self.failed = false,
            Err(err) if !self.failed => {
                self.failed = true;
                eprintln!("nicolo_bros: cannot save to {}: {err}", self.path.display());
            }
            Err(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nicolo_bros::game::Character;

    /// A folder of its own for each test, gone at the end.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("nicolo-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            Self(path)
        }

        fn save(&self) -> PathBuf {
            self.0.join("deep/save.toml")
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn progress() -> Progress {
        Progress {
            lives: 5,
            score: 1234,
            character: Character::Lola,
            both: true,
            two_players: true,
            world: "2-caverns".into(),
            place: "star".into(),
            cleared: ["1-meadow/1".to_owned(), "1-meadow/2".to_owned()].into(),
            secrets: ["1-meadow/2".to_owned()].into(),
            ..Progress::default()
        }
    }

    #[test]
    fn what_is_stored_is_loaded() {
        let folder = Folder::new("round-trip");
        assert_eq!(
            load(&folder.save()),
            Some(Progress::default()),
            "no file yet"
        );
        store(&folder.save(), &progress()).unwrap();
        store(&folder.save(), &progress()).unwrap();
        assert_eq!(load(&folder.save()), Some(progress()));
        let files = std::fs::read_dir(folder.save().parent().unwrap()).unwrap();
        assert_eq!(files.count(), 1, "no temporary file left");
    }

    #[test]
    fn a_broken_save_is_set_aside_not_lost() {
        let folder = Folder::new("broken");
        let path = folder.save();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        for (i, broken) in [&b"lives = \"many\""[..], b"\xff\xfe\x00", b"lives = -3"]
            .into_iter()
            .enumerate()
        {
            std::fs::write(&path, broken).unwrap();
            assert_eq!(load(&path), Some(Progress::default()));
            assert!(!path.exists());
            let name = ["toml.bad", "toml.bad2", "toml.bad3"][i];
            assert_eq!(std::fs::read(path.with_extension(name)).unwrap(), broken);
        }
    }

    #[test]
    fn a_save_from_a_later_game_is_left_alone() {
        let folder = Folder::new("later");
        let path = folder.save();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        for text in [
            "version = 2\nscore = 7\n",
            "version = 2\nlives = \"infinite\"\n",
            "version = \"2.1\"\n",
            "version = 2.1\n",
        ] {
            std::fs::write(&path, text).unwrap();
            assert_eq!(load(&path), None, "{text}");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
            let files = std::fs::read_dir(path.parent().unwrap()).unwrap();
            assert_eq!(files.count(), 1, "nothing set aside");
        }
    }

    #[test]
    fn a_save_from_before_versions_loads_whole_and_gets_one() {
        let folder = Folder::new("first");
        let path = folder.save();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        // Written by the game as it was before fate runs, the second hero and versions.
        let old = r#"lives = 7
score = 48210
coins = 63
high_score = 91300
character = "Lola"
world = "2-caverns"
place = "2"
cleared = ["1-meadow/1", "1-meadow/2", "1-meadow/3", "2-caverns/1"]
secrets = ["1-meadow/2"]
"#;
        std::fs::write(&path, old).unwrap();
        let loaded = load(&path).unwrap();
        let levels = ["1-meadow/1", "1-meadow/2", "1-meadow/3", "2-caverns/1"];
        let expected = Progress {
            lives: 7,
            score: 48210,
            coins: 63,
            high_score: 91300,
            character: Character::Lola,
            world: "2-caverns".into(),
            place: "2".into(),
            cleared: levels.map(str::to_owned).into(),
            secrets: ["1-meadow/2".to_owned()].into(),
            ..Progress::default()
        };
        assert_eq!(loaded, expected);
        store(&path, &loaded).unwrap();
        let written = std::fs::read_to_string(&path).unwrap();
        assert!(written.contains(&format!("version = {SAVE_VERSION}\n")));
        assert_eq!(load(&path), Some(expected));
    }

    #[test]
    fn fields_missing_or_unknown_are_no_obstacle() {
        let folder = Folder::new("versions");
        let path = folder.save();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "score = 7\nfrom_the_future = true\n").unwrap();
        let expected = Progress {
            score: 7,
            ..Progress::default()
        };
        assert_eq!(load(&path), Some(expected));
    }

    #[test]
    fn the_saver_writes_changes_only_and_survives_failure() {
        let folder = Folder::new("saver");
        let mut saver = Saver::new(folder.save(), Progress::default());
        saver.keep(&Progress::default());
        assert!(!folder.save().exists());
        saver.keep(&progress());
        assert_eq!(load(&folder.save()), Some(progress()));
        // A folder where the file should be: reported, not fatal.
        let blocked = folder.0.join("blocked");
        std::fs::create_dir_all(blocked.join("save.toml/x")).unwrap();
        assert_eq!(load(&blocked.join("save.toml")), None);
        assert!(blocked.join("save.toml/x").is_dir(), "left alone");
        Saver::new(blocked.join("save.toml"), Progress::default()).keep(&progress());
    }

    #[test]
    fn the_file_is_where_each_system_keeps_data() {
        let env = |name: &str| match name {
            "HOME" => Some(PathBuf::from("/home/n")),
            "XDG_DATA_HOME" => Some(PathBuf::from("relative")),
            _ => None,
        };
        let linux = path_from(env, "linux").unwrap();
        assert_eq!(
            linux,
            PathBuf::from("/home/n/.local/share/nicolo_bros/save.toml")
        );
        let mac = path_from(env, "macos").unwrap();
        assert!(mac.starts_with("/home/n/Library/Application Support"));
        assert_eq!(path_from(|_| None, "linux"), None);
        assert_eq!(path_from(env, "windows"), None);
    }
}
