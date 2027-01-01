//! Embeds the worlds (`worlds/*/`, see [`embed_worlds`]) and renders every
//! sound in the game at build time, with Sonomorph's chip8
//! engine (`sonomorph::chip8::render_file`, the `render` feature of the
//! build-dependency).
//!
//! Every `audio/music/*.abc` and `audio/sfx/*.abc` score becomes
//! `OUT_DIR/<stem>.ulaw`: mono 8-bit G.711 mu-law at [`SAMPLE_RATE`], which
//! `src/audio/cue.rs` embeds with `include_bytes!`. So the game binary carries
//! rendered audio and runs no C; a sound is a text file, and rebuilding
//! re-renders it, deterministically (same score, same bytes, any machine).
//!
//! - A `%%loop on` score (the music) keeps its exact rendered length: the
//!   loop point is its last sample, so trimming it would put a gap or a jump
//!   in the seam.
//! - Every other score (effects and stingers) loses the near-silence the
//!   engine renders after its last release (samples within one 8-bit step of
//!   zero, `|s| <= 256`), so its mixer voice frees itself the moment the
//!   sound ends.
//!
//! A score that does not render, or renders only silence, fails the build
//! with its path in the message.

use std::path::{Path, PathBuf};

/// The rate every score is rendered at. Must match
/// `sonomorph::chip8::MixerConfig::sample_rate` (22,050 Hz by default), which
/// is the rate the mixer reads the embedded samples at; `src/audio` tests it.
const SAMPLE_RATE: u32 = 22_050;

/// Where the scores live, relative to the crate root.
const SCORE_DIRS: [&str; 2] = ["audio/music", "audio/sfx"];

/// Trailing samples at or under this magnitude are trimmed from a non-loop:
/// one 8-bit step of the 16-bit render.
const SILENCE: u16 = 256;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    embed_worlds(&out_dir);

    let mut scores = Vec::new();
    for dir in SCORE_DIRS {
        // A score added or removed changes the directory.
        println!("cargo:rerun-if-changed={dir}");
        let entries = std::fs::read_dir(dir)
            .unwrap_or_else(|err| panic!("audio: cannot list the scores in {dir}: {err}"));
        for entry in entries {
            let path = entry
                .unwrap_or_else(|err| panic!("audio: cannot list the scores in {dir}: {err}"))
                .path();
            if path.extension().is_some_and(|ext| ext == "abc") {
                println!("cargo:rerun-if-changed={}", path.display());
                scores.push(path);
            }
        }
    }
    scores.sort();
    check_unique_stems(&scores);

    // The engine is reentrant: render on every core, one score at a time each.
    let next = std::sync::atomic::AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..workers.min(scores.len()) {
            scope.spawn(|| {
                while let Some(score) =
                    scores.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    let bytes = render(score);
                    let out = out_dir.join(format!("{}.ulaw", stem(score)));
                    std::fs::write(&out, bytes).unwrap_or_else(|err| {
                        panic!("audio: cannot write {}: {err}", out.display())
                    });
                }
            });
        }
    });
}

/// Writes `OUT_DIR/worlds.rs`: the `WORLDS` table `src/game/campaign.rs`
/// includes, one entry per folder of `worlds/`, in name order. The files are
/// embedded as they are; the game parses them, and its tests check them.
fn embed_worlds(out_dir: &Path) {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets it"));
    let list = |dir: &Path| -> Vec<PathBuf> {
        println!("cargo:rerun-if-changed={}", dir.display());
        let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
            .and_then(|entries| entries.map(|e| e.map(|e| e.path())).collect())
            .unwrap_or_else(|err| panic!("worlds: cannot list {}: {err}", dir.display()));
        paths.sort();
        paths
    };
    let embed = |path: &Path| {
        println!("cargo:rerun-if-changed={}", path.display());
        format!("include_str!({:?})", path.display().to_string())
    };
    let mut out =
        String::from("/// Every folder of `worlds/`.\nconst WORLDS: &[WorldFiles] = &[\n");
    for dir in list(&root.join("worlds")).iter().filter(|p| p.is_dir()) {
        let folder = dir
            .file_name()
            .and_then(|n| n.to_str())
            .expect("a world's folder has a UTF-8 name");
        let levels: String = list(dir)
            .iter()
            .filter(|p| p.extension().is_some_and(|e| e == "txt") && stem(p) != "map")
            .map(|p| format!("        ({:?}, {}),\n", stem(p), embed(p)))
            .collect();
        out += &format!(
            "    WorldFiles {{\n        folder: {folder:?},\n        config: {},\n        map: {},\n        levels: &[\n{levels}        ],\n    }},\n",
            embed(&dir.join("world.toml")),
            embed(&dir.join("map.txt")),
        );
    }
    out += "];\n";
    std::fs::write(out_dir.join("worlds.rs"), out)
        .unwrap_or_else(|err| panic!("worlds: cannot write the table: {err}"));
}

/// One score, rendered, trimmed unless it loops, and encoded to mu-law.
fn render(score: &Path) -> Vec<u8> {
    let text = std::fs::read_to_string(score)
        .unwrap_or_else(|err| panic!("audio: cannot read score {}: {err}", score.display()));
    let mut samples = sonomorph::chip8::render_file(score, SAMPLE_RATE)
        .unwrap_or_else(|err| panic!("audio: score {} did not render: {err}", score.display()));
    if !loops(&text) {
        while samples.last().is_some_and(|s| s.unsigned_abs() <= SILENCE) {
            samples.pop();
        }
    }
    if samples.iter().all(|s| s.unsigned_abs() <= SILENCE) {
        panic!(
            "audio: score {} rendered only silence: does it have notes, and an amp above 0?",
            score.display()
        );
    }
    samples
        .into_iter()
        .map(sonomorph::chip8::mulaw::encode)
        .collect()
}

/// Whether the score asks for a seamless loop: a `%%loop` line that says
/// `on`, read the way the engine reads it.
fn loops(text: &str) -> bool {
    text.lines()
        .filter_map(|line| line.strip_prefix("%%loop"))
        .any(|rest| rest.contains("on"))
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_else(|| panic!("{} has no UTF-8 name", path.display()))
        .to_owned()
}

/// Two scores with one stem would write one `.ulaw` file.
fn check_unique_stems(scores: &[PathBuf]) {
    for (i, a) in scores.iter().enumerate() {
        if let Some(b) = scores[i + 1..].iter().find(|b| stem(b) == stem(a)) {
            panic!(
                "audio: {} and {} would both render to {}.ulaw: rename one",
                a.display(),
                b.display(),
                stem(a)
            );
        }
    }
}
