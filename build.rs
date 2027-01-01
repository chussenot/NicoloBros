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
//! The music is rendered in layers, so the game can mix it as it plays: a
//! loop's `% @layer <name> <voices>` lines say which voices make each of
//! [`LAYERS`], each layer becomes `OUT_DIR/<stem>.<layer>.ulaw`, all of one
//! length, and `% @chords` gives the harmony. `OUT_DIR/scores.rs` ties them
//! together for `src/audio/score.rs`.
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

/// The layers of a loop, in the order `src/audio/score.rs` names them.
const LAYERS: [&str; 5] = ["base", "groove", "lead", "spark", "danger"];

/// One file to render: a score, or one layer of it.
struct Job {
    abc: PathBuf,
    /// The output's name, without `.ulaw`.
    name: String,
}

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

    let (loops, shots): (Vec<_>, Vec<_>) = scores.iter().partition(|p| loops(&read(p)));
    let mut jobs: Vec<Job> = shots
        .into_iter()
        .map(|p| Job {
            abc: p.clone(),
            name: stem(p),
        })
        .collect();
    let mut table = String::new();
    for score in loops {
        table += &split(score, &out_dir, &mut jobs);
    }
    std::fs::write(out_dir.join("scores.rs"), table)
        .unwrap_or_else(|err| panic!("audio: cannot write the table of scores: {err}"));

    // The engine is reentrant: render on every core, one file at a time each.
    let next = std::sync::atomic::AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..workers.min(jobs.len()) {
            scope.spawn(|| {
                while let Some(job) =
                    jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    let out = out_dir.join(format!("{}.ulaw", job.name));
                    std::fs::write(&out, render(&job.abc)).unwrap_or_else(|err| {
                        panic!("audio: cannot write {}: {err}", out.display())
                    });
                }
            });
        }
    });
}

/// Splits a loop into one score per layer, queues them, and returns the Rust
/// constant that describes it. Every voice belongs to exactly one layer; a
/// score with no `@layer` line is all `base`.
fn split(score: &Path, out_dir: &Path, jobs: &mut Vec<Job>) -> String {
    let (text, stem) = (read(score), stem(score));
    let bad = |what: String| -> ! { panic!("audio: {}: {what}", score.display()) };
    let tagged = |tag: &str| -> Vec<String> {
        text.lines()
            .filter_map(|l| l.strip_prefix("% @")?.strip_prefix(tag))
            .map(str::to_owned)
            .collect()
    };
    let voice_of = |line: &str| -> Option<String> {
        let rest = line.strip_prefix("V:")?;
        rest.split_whitespace().next().map(str::to_owned)
    };
    let voices: Vec<String> = text.lines().filter_map(voice_of).collect();

    let mut layers: Vec<(String, Vec<String>)> = tagged("layer")
        .iter()
        .map(|line| {
            let mut words = line.split_whitespace().map(str::to_owned);
            let name = words.next().unwrap_or_default();
            if !LAYERS.contains(&name.as_str()) {
                bad(format!("no layer is called {name:?}: {LAYERS:?}"));
            }
            (name, words.collect())
        })
        .collect();
    if layers.is_empty() {
        layers.push(("base".to_owned(), voices.clone()));
    }
    if !layers.iter().any(|(name, _)| name == "base") {
        bad("no base layer: standing still would be silent".to_owned());
    }
    for voice in &voices {
        let n = layers.iter().filter(|(_, v)| v.contains(voice)).count();
        if n != 1 {
            bad(format!("voice {voice} is in {n} layers, not one"));
        }
    }
    for voice in layers.iter().flat_map(|(_, v)| v) {
        if !voices.contains(voice) {
            bad(format!("a layer names {voice}, which is not a voice"));
        }
    }

    let mut fields = String::new();
    for layer in LAYERS {
        let Some((_, kept)) = layers.iter().find(|(name, _)| name == layer) else {
            fields += "        &[],\n";
            continue;
        };
        let mut keep = true;
        let part: String = text
            .lines()
            .filter(|line| {
                if let Some(voice) = voice_of(line) {
                    keep = kept.contains(&voice);
                }
                keep
            })
            .flat_map(|line| [line, "\n"])
            .collect();
        let name = format!("{stem}.{layer}");
        let abc = out_dir.join(format!("{name}.abc"));
        std::fs::write(&abc, part)
            .unwrap_or_else(|err| panic!("audio: cannot write {}: {err}", abc.display()));
        fields +=
            &format!("        include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{name}.ulaw\")),\n");
        jobs.push(Job { abc, name });
    }

    let bpm: f32 = text
        .lines()
        .find_map(|l| l.strip_prefix("Q:1/4="))
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or_else(|| bad("no tempo (Q:1/4=...)".to_owned()));
    let mut chords = String::new();
    for bar in tagged("chords")
        .iter()
        .flat_map(|line| line.split_whitespace())
        .filter(|word| *word != "|")
    {
        // `C` lasts the bar; `C,G` changes half-way.
        let (first, second) = bar.split_once(',').unwrap_or((bar, bar));
        for name in [first, second] {
            let triad = triad(name).unwrap_or_else(|| bad(format!("{name:?} is not a chord")));
            chords += &format!("{triad:?}, ");
        }
    }
    format!(
        "pub const {}: Score = Score {{\n    bpm: {bpm:?},\n    chords: &[{chords}],\n    layers: [\n{fields}    ],\n}};\n",
        stem.to_uppercase()
    )
}

/// The notes of `G`, `F#`, `Am`, `F#m`, in semitones above C, lowest first.
fn triad(name: &str) -> Option<[u8; 3]> {
    let (name, third) = match name.strip_suffix('m') {
        Some(root) => (root, 3),
        None => (name, 4),
    };
    let (letter, sharp) = match name.strip_suffix('#') {
        Some(letter) => (letter, 1),
        None => (name, 0),
    };
    let root = match letter {
        "C" => 0,
        "D" => 2,
        "E" => 4,
        "F" => 5,
        "G" => 7,
        "A" => 9,
        "B" => 11,
        _ => return None,
    } + sharp;
    let mut notes = [root % 12, (root + third) % 12, (root + 7) % 12];
    notes.sort_unstable();
    Some(notes)
}

fn read(score: &Path) -> String {
    std::fs::read_to_string(score)
        .unwrap_or_else(|err| panic!("audio: cannot read score {}: {err}", score.display()))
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
    let text = read(score);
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
