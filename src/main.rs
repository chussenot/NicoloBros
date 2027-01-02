//! NicoloBros entry point: reads the command line, opens the window and runs
//! the frame loop. The simulation and the sound live in the `nicolo_bros`
//! library; the frontend (drawing, input, the frame's logic) in `render`.

// Only the simulation, in the library, has to do without them.
#![allow(clippy::disallowed_methods)]

use std::io::Write;
use std::path::Path;

use macroquad::prelude::{
    get_frame_time, get_screen_data, is_quit_requested, next_frame, prevent_quit, screen_height,
    screen_width, Conf,
};

mod render;

use nicolo_bros::game::Campaign;
use nicolo_bros::playtest::{self, Moment, Part, Session};

use render::app::App;
use render::cli::{self, Command, Options};
use render::recorder::Recorder;
use render::{input, save, Graphics};

/// With `--frames`, every frame advances the game by exactly this much, so
/// a headless run is the same on any machine however fast it draws.
const HEADLESS_FRAME_SECS: f32 = 1.0 / 60.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "NicoloBros".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: false,
        ..Default::default()
    }
}

fn main() {
    let mut options = match cli::parse(std::env::args().skip(1)) {
        Ok(Command::Run(options)) => options,
        Ok(Command::Report(path)) => {
            match playtest::report(&path) {
                Ok(text) => {
                    let _ = std::io::stdout().write_all(text.as_bytes());
                }
                Err(err) => {
                    eprintln!("nicolo_bros: cannot read {}: {err}", path.display());
                    std::process::exit(1);
                }
            }
            return;
        }
        Ok(Command::Help) => {
            // A closed pipe (`| head`) is not an error worth a panic.
            let _ = std::io::stdout().write_all(cli::USAGE.as_bytes());
            return;
        }
        Err(err) => {
            eprintln!("nicolo_bros: {err}\n\n{}", cli::USAGE);
            std::process::exit(2);
        }
    };
    if let Some(name) = &options.level {
        if Campaign::shipped().find(name).is_none() {
            eprintln!("nicolo_bros: there is no level {name}\n\n{}", cli::USAGE);
            std::process::exit(2);
        }
    }
    if let Some(name) = options
        .playtest
        .as_ref()
        .filter(|_| !options.ask.is_empty())
    {
        let path = playtest::path_of(name);
        let (from, to) = (std::io::stdin().lock(), std::io::stdout());
        if let Err(err) = playtest::ask(&path, &options.ask, from, to) {
            eprintln!("nicolo_bros: cannot write in {}: {err}", path.display());
            std::process::exit(1);
        }
        return;
    }
    let clip = options.clip.as_ref().map(|(path, at)| {
        part_of(path, *at).unwrap_or_else(|err| {
            eprintln!("nicolo_bros: cannot show {}: {err}", path.display());
            std::process::exit(1);
        })
    });
    // A clip leaves the save alone.
    if clip.is_none() {
        options.save = options.save_path(save::default_path());
    }
    // Fail on an unwritable screenshot path now, before a window opens and
    // the run is spent.
    if let Some(path) = &options.screenshot {
        if let Err(err) = check_writable(path) {
            eprintln!(
                "nicolo_bros: cannot write the screenshot to {}: {err}",
                path.display()
            );
            std::process::exit(2);
        }
    }
    macroquad::Window::from_config(window_conf(), run(options, clip));
}

/// The frame loop. Returns when the window closes, Esc is pressed on the
/// title screen, or `--frames` frames have been drawn.
async fn run(options: Options, clip: Option<(Part, u64)>) {
    let gfx = Graphics::load();
    let mut app = App::new(&options);
    if let Some((part, tick)) = clip {
        app.show_clip(&part, tick);
    }
    if let Some(name) = &options.playtest {
        let path = playtest::path_of(name);
        // Somebody is about to play for it: no record, no game.
        if let Err(err) = app.record_session(&path) {
            eprintln!("nicolo_bros: cannot record in {}: {err}", path.display());
            std::process::exit(1);
        }
        // So that closing the window ends the loop below, and the recording with it.
        prevent_quit();
    }
    let mut frames: u64 = 0;
    let mut recorder = options.record.as_deref().and_then(|dir| {
        Recorder::new(dir)
            .map_err(|err| eprintln!("nicolo_bros: cannot record in {}: {err}", dir.display()))
            .ok()
    });
    loop {
        let secs = if options.frames.is_some() {
            HEADLESS_FRAME_SECS
        } else {
            get_frame_time()
        };
        let (held, pressed) = input::read_keys();
        let (w, h) = (screen_width(), screen_height());
        app.update(secs, held, pressed, w, h);
        app.draw(&gfx, w, h);
        frames += 1;
        if let Some(tape) = &mut recorder {
            if let Err(err) = tape.frame(&app.record_sound()) {
                eprintln!("nicolo_bros: the recording stops: {err}");
                recorder = None;
            }
        }
        let all = options.frames.is_some_and(|limit| frames >= limit);
        if all || app.wants_quit() || is_quit_requested() {
            if let Some(path) = &options.screenshot {
                save_screenshot(path);
            }
            if let Some(Err(err)) = recorder.take().map(Recorder::finish) {
                eprintln!("nicolo_bros: the recording is not complete: {err}");
            }
            break;
        }
        next_frame().await;
    }
    app.close_session();
}

/// The part of the session at `path` that the moment `at` is in, and the step to show it from.
fn part_of(path: &Path, at: Moment) -> std::io::Result<(Part, u64)> {
    /// Steps shown before the moment: 5 s.
    const BEFORE: u64 = 600;
    let mut parts = Session::load(path)?.parts;
    if at.part > parts.len() {
        let why = format!("it has no part {}", at.part);
        return Err(std::io::Error::other(why));
    }
    let part = parts.swap_remove(at.part - 1);
    let mut end = 0;
    let parted = part.replay(|_, game, _| end = game.ticks());
    if at.tick > end {
        let why = format!("part {} ends at step {end}", at.part);
        return Err(std::io::Error::other(why));
    }
    if let Some(tick) = parted {
        eprintln!("nicolo_bros: this is not the game that was played, from step {tick} on");
    }
    Ok((part, at.tick.saturating_sub(BEFORE)))
}

/// Creates (or truncates) the file, to find out early whether it can be.
fn check_writable(path: &Path) -> std::io::Result<()> {
    if path.to_str().is_none() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "the path is not valid UTF-8",
        ));
    }
    std::fs::File::create(path).map(drop)
}

/// Saves what is on screen now as a PNG.
fn save_screenshot(path: &Path) {
    match path.to_str() {
        Some(name) => {
            get_screen_data().export_png(name);
            eprintln!("nicolo_bros: saved {}", path.display());
        }
        None => eprintln!("nicolo_bros: cannot save the screenshot: the path is not UTF-8"),
    }
}
