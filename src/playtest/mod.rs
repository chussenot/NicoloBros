//! Recording what somebody plays, to look at it afterwards.
//!
//! A session is one text file (see [`tape`]). Each launch of the game adds a part to it: how
//! the game started, then every frame with the inputs of its steps. Since the simulation is a
//! function of just that, a [`Part`] plays again into the same game, on any machine with the
//! same commit.

mod clip;
mod reader;
pub mod report;
pub mod tape;

use std::path::{Path, PathBuf};
use std::process::Command;

pub use clip::Clip;
pub use reader::Moment;
pub use report::report;
pub use tape::{ask, Frame, Header, Mark, Part, Session, Tape, Window};

/// The repository the game was built in.
const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// Where the session called `name` is kept, wherever the game is launched from.
pub fn path_of(name: &str) -> PathBuf {
    let file = format!("{name}.session");
    Path::new(ROOT).join("docs/phase-8/sessions").join(file)
}

/// What the game is built from.
const SOURCES: [&str; 9] = [
    "src",
    "worlds",
    "rooms",
    "labs",
    "audio",
    "build.rs",
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
];

/// The commit this game was built from, with `-dirty` after it if its sources were changed
/// since; `unknown` without git or the repository. It is read now, not when the game was
/// built: a game built before a change says the wrong one, and its hashes then tell.
pub fn commit() -> String {
    let git = |args: &[&str]| Command::new("git").args(["-C", ROOT]).args(args).output();
    let head = match git(&["rev-parse", "HEAD"]) {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).trim().to_owned(),
        _ => return "unknown".to_owned(),
    };
    let mut changes = vec!["status", "--porcelain", "--"];
    changes.extend(SOURCES);
    match git(&changes) {
        Ok(out) if out.status.success() && out.stdout.is_empty() => head,
        _ => head + "-dirty",
    }
}

/// The system the game runs on, and how it was built.
pub fn system() -> String {
    let build = match cfg!(debug_assertions) {
        true => "debug",
        false => "release",
    };
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    format!("{os} {arch} {build}")
}
