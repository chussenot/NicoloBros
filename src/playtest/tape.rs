//! The file of a session.
//!
//! Lines of text, each a record named by its first word. A frame is written in one go when it
//! ends, so a crash or a closed window loses that frame at most.
//!
//! ```text
//! part 1                  another launch of the game, in version 1 of this format
//! > commit = "..."        its header, in TOML: a `Header`
//! go                      the header is whole: the game starts
//! v 1280 720 0.8 false    the window, the volume (0 when muted) and the calm option, on change
//! b own-run 42            a run begun from the title screen
//! m good                  the player marked this moment
//! f 16667 2 2             a frame: how long the one before lasted, in millionths of a second,
//!                         and the input of each step it ran, as `bits` packs them
//! h 120 0123456789abcdef  after so many steps, the hash of the game
//! end                     the game was closed in order
//! ? What annoyed you?     a question asked after the session
//! = The bats              and the answer to it, empty if there was none
//! ```

use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, BufRead, Read, Seek, SeekFrom, Write as _};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::game::{Begin, Game, GameEvent, Input, Pad, Setup};

/// The version of the format.
const VERSION: u32 = 1;
/// Steps between two hashes: a second.
const HASH_EVERY: u64 = 120;

/// What the player thought of a moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mark {
    Good,
    Bad,
}

impl Mark {
    pub fn name(self) -> &'static str {
        match self {
            Mark::Good => "good",
            Mark::Bad => "bad",
        }
    }
}

/// What a frame is shown in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub width: f32,
    pub height: f32,
    /// What can be heard: 0 when muted, or without a sound card.
    pub volume: f32,
    pub calm: bool,
}

/// The start of a part.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Header {
    /// The commit the game was built from.
    pub commit: String,
    /// The system it ran on.
    pub system: String,
    pub setup: Setup,
}

/// Writes a part as it is played.
pub struct Tape {
    file: File,
    /// The records of the frame under way.
    lines: String,
    /// The inputs of its steps.
    steps: String,
    window: Option<Window>,
    /// The steps the game had made at the last hash.
    hashed: u64,
}

impl Tape {
    /// Adds a part to the session at `path`, which may not exist yet. It fails while another
    /// game records in it.
    pub fn open(path: &Path, header: &Header) -> io::Result<Tape> {
        let (mut file, end) = add_to(path)?;
        let toml = toml::to_string(header).map_err(io::Error::other)?;
        let mut text = format!("part {VERSION}\n");
        for line in toml.lines() {
            text += &format!("> {line}\n");
        }
        text += "go\n";
        if let Err(err) = file.write_all(text.as_bytes()) {
            // Half of it would be in the way of whoever reads the rest.
            file.set_len(end)?;
            return Err(err);
        }
        Ok(Tape {
            file,
            lines: String::new(),
            steps: String::new(),
            window: None,
            hashed: 0,
        })
    }

    pub fn window(&mut self, window: Window) {
        if self.window != Some(window) {
            self.window = Some(window);
            let Window {
                width,
                height,
                volume,
                calm,
            } = window;
            self.record(format_args!("v {width} {height} {volume} {calm}"));
        }
    }

    /// A run begun from the title screen, before the steps of this frame.
    pub fn begin(&mut self, begin: Begin) {
        self.record(format_args!("b {begin}"));
    }

    pub fn mark(&mut self, mark: Mark) {
        self.record(format_args!("m {}", mark.name()));
    }

    pub fn step(&mut self, input: &Input) {
        let _ = write!(self.steps, " {:x}", bits(input));
    }

    /// The frame is over: writes it. `secs` is how long the one before lasted.
    pub fn frame(&mut self, secs: f32, game: &Game) -> io::Result<()> {
        // A float beyond what the integer holds, or not a number, is cut to fit.
        let micros = (secs * 1e6).round() as u32;
        let steps = std::mem::take(&mut self.steps);
        self.record(format_args!("f {micros}{steps}"));
        if game.ticks() >= self.hashed + HASH_EVERY {
            self.hash(game);
        }
        self.flush()
    }

    /// The game was closed in order.
    pub fn close(mut self, game: &Game) -> io::Result<()> {
        self.hash(game);
        self.record(format_args!("end"));
        self.flush()
    }

    fn hash(&mut self, game: &Game) {
        self.hashed = game.ticks();
        let (ticks, hash) = (self.hashed, game.state_hash());
        self.record(format_args!("h {ticks} {hash:016x}"));
    }

    fn record(&mut self, line: std::fmt::Arguments<'_>) {
        let _ = writeln!(self.lines, "{line}");
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.write_all(self.lines.as_bytes())?;
        self.lines.clear();
        Ok(())
    }
}

/// Asks each question on `to`, and adds it to the session at `path` with the line that `from`
/// gives for it: an empty one is an answer too, and so is none at all. Somebody has to have
/// played that session.
pub fn ask(
    path: &Path,
    questions: &[String],
    mut from: impl BufRead,
    mut to: impl io::Write,
) -> io::Result<()> {
    if !path.exists() {
        return Err(io::ErrorKind::NotFound.into());
    }
    let (mut file, _) = add_to(path)?;
    for question in questions {
        // First of all: closing the terminal ends this program, and is no answer either.
        file.write_all(format!("? {}\n", line(question)).as_bytes())?;
        write!(to, "\n{question}\n> ")?;
        to.flush()?;
        let mut answer = Vec::new();
        from.read_until(b'\n', &mut answer)?;
        let answer = line(&String::from_utf8_lossy(&answer));
        file.write_all(format!("= {answer}\n").as_bytes())
            .map_err(|err| io::Error::other(format!("{err}. Not kept: {answer}")))?;
    }
    writeln!(to)
}

/// `text` as one line: a space for anything that is not a character to read.
fn line(text: &str) -> String {
    text.trim().replace(char::is_control, " ")
}

/// The file at `path`, at its end, and how long it is. It is nobody else's until it is closed.
fn add_to(path: &Path) -> io::Result<(File, u64)> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut file = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    file.try_lock()?;
    let end = drop_cut(&mut file)?;
    Ok((file, end))
}

/// Removes what was cut short at the end of `file`, and leaves it there: a line, which could
/// be read as another, or a part that did not start. Returns how long the file is then.
fn drop_cut(file: &mut File) -> io::Result<u64> {
    let mut text = Vec::new();
    file.read_to_end(&mut text)?;
    let end = whole(&String::from_utf8_lossy(&text)).len() as u64;
    file.set_len(end)?;
    file.seek(SeekFrom::End(0))
}

/// `text` without a last line, or a last part, that was cut short.
fn whole(text: &str) -> &str {
    let text = &text[..text.rfind('\n').map_or(0, |end| end + 1)];
    let part = match text.rfind("\npart ") {
        Some(before) => before + 1,
        None if text.starts_with("part ") => 0,
        None => return text,
    };
    match text[part..].contains("\ngo\n") {
        true => text,
        false => &text[..part],
    }
}

/// A frame as it was played.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frame {
    /// How long the frame before it lasted, in millionths of a second.
    pub micros: u32,
    /// Set when it changed.
    pub window: Option<Window>,
    /// Begun from the title screen, before the steps.
    pub begin: Option<Begin>,
    pub marks: Vec<Mark>,
    pub steps: Vec<Input>,
}

/// One launch of the game.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub header: Header,
    pub frames: Vec<Frame>,
    /// The hash of the game after so many steps.
    pub hashes: Vec<(u64, u64)>,
    /// Closed in order, not killed.
    pub closed: bool,
}

impl Part {
    /// Plays it again, showing `see` the game after each step, with the number of its frame
    /// and what happened in it. Returns the number of steps
    /// at which the game was no longer the recorded one, if it came to that: it is then
    /// another commit, or a bug.
    pub fn replay(&self, mut see: impl FnMut(usize, &Game, &[GameEvent])) -> Option<u64> {
        let mut game = self.header.setup.game();
        let mut hashes = self.hashes.iter().peekable();
        let mut parted = None;
        for (i, frame) in self.frames.iter().enumerate() {
            if let Some(begin) = frame.begin {
                game.begin(begin);
            }
            for input in &frame.steps {
                game.step(input);
                let events = game.drain_events();
                see(i, &game, &events);
            }
            while let Some((ticks, hash)) = hashes.next_if(|(ticks, _)| *ticks <= game.ticks()) {
                let same = *ticks == game.ticks() && *hash == game.state_hash();
                if !same && parted.is_none() {
                    parted = Some(*ticks);
                }
            }
        }
        // A game that ends before its hashes do is not the recorded one either.
        parted.or(hashes.next().map(|(ticks, _)| *ticks))
    }
}

/// Everything in a session's file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Session {
    pub parts: Vec<Part>,
    /// Each question, and what was answered to it.
    pub answers: Vec<(String, String)>,
}

impl Session {
    pub fn load(path: &Path) -> io::Result<Session> {
        // Cut short, it may end in the middle of a letter.
        let text = std::fs::read(path)?;
        Session::parse(&String::from_utf8_lossy(&text)).map_err(io::Error::other)
    }

    /// Reads a session. What was being written when the game was killed is left out.
    pub fn parse(text: &str) -> Result<Session, String> {
        let mut session = Session::default();
        let mut frame = Frame::default();
        let mut lines = whole(text).lines().enumerate().peekable();
        while let Some((i, line)) = lines.next() {
            let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
            let bad = || format!("line {}: {line:?} is not a record", i + 1);
            match word {
                "part" if rest == VERSION.to_string() => {
                    let mut toml = String::new();
                    while let Some((_, line)) = lines.next_if(|(_, l)| l.starts_with("> ")) {
                        toml += &line[2..];
                        toml.push('\n');
                    }
                    lines.next_if(|(_, l)| *l == "go").ok_or_else(bad)?;
                    let header = toml::from_str(&toml)
                        .map_err(|err| format!("line {}: {}", i + 1, err.message()))?;
                    let header: Header = header;
                    if !header.setup.is_known() {
                        return Err(format!("line {}: there is no such level", i + 1));
                    }
                    session.parts.push(Part {
                        header,
                        frames: Vec::new(),
                        hashes: Vec::new(),
                        closed: false,
                    });
                    frame = Frame::default();
                    continue;
                }
                "?" => {
                    session.answers.push((rest.to_owned(), String::new()));
                    continue;
                }
                "=" => {
                    let last = session.answers.last_mut().ok_or_else(bad)?;
                    last.1 = rest.to_owned();
                    continue;
                }
                _ => {}
            }
            let part = session.parts.last_mut().ok_or_else(bad)?;
            match word {
                "v" => frame.window = Some(window(rest).ok_or_else(bad)?),
                "b" => frame.begin = Some(rest.parse().map_err(|_| bad())?),
                "m" => {
                    let marks = [Mark::Good, Mark::Bad];
                    let mark = marks.into_iter().find(|m| m.name() == rest);
                    frame.marks.push(mark.ok_or_else(bad)?);
                }
                "f" => {
                    let mut words = rest.split(' ');
                    let micros = words.next().and_then(|w| w.parse().ok());
                    frame.micros = micros.ok_or_else(bad)?;
                    frame.steps = words
                        .map(|w| u32::from_str_radix(w, 16).ok().and_then(input))
                        .collect::<Option<_>>()
                        .ok_or_else(bad)?;
                    part.frames.push(std::mem::take(&mut frame));
                }
                "h" => {
                    let (ticks, hash) = rest.split_once(' ').ok_or_else(bad)?;
                    let hash = u64::from_str_radix(hash, 16).map_err(|_| bad())?;
                    part.hashes.push((ticks.parse().map_err(|_| bad())?, hash));
                }
                "end" => part.closed = true,
                _ => return Err(bad()),
            }
        }
        Ok(session)
    }
}

fn window(text: &str) -> Option<Window> {
    let mut words = text.split(' ');
    let window = Window {
        width: words.next()?.parse().ok()?,
        height: words.next()?.parse().ok()?,
        volume: words.next()?.parse().ok()?,
        calm: words.next()?.parse().ok()?,
    };
    words.next().is_none().then_some(window)
}

/// An input as a number, a bit for each key.
fn bits(input: &Input) -> u32 {
    // Every field by name: a new one does not compile until it is here.
    let Input {
        left,
        right,
        jump,
        jump_pressed,
        run,
        start_pressed,
        pause_pressed,
        dash_pressed,
        familiar_pressed,
        slam_pressed,
        switch_pressed,
        wait_pressed,
        shake_pressed,
        up,
        down,
        back_pressed,
        second,
    } = *input;
    let Pad {
        left: left_2,
        right: right_2,
        jump: jump_2,
        jump_pressed: jump_pressed_2,
        run: run_2,
        dash_pressed: dash_pressed_2,
        familiar_pressed: familiar_pressed_2,
        slam_pressed: slam_pressed_2,
    } = second;
    let keys = [
        left,
        right,
        jump,
        jump_pressed,
        run,
        start_pressed,
        pause_pressed,
        dash_pressed,
        familiar_pressed,
        slam_pressed,
        switch_pressed,
        wait_pressed,
        shake_pressed,
        up,
        down,
        back_pressed,
        left_2,
        right_2,
        jump_2,
        jump_pressed_2,
        run_2,
        dash_pressed_2,
        familiar_pressed_2,
        slam_pressed_2,
    ];
    let bit = |(i, key): (usize, bool)| u32::from(key) << i;
    keys.into_iter().enumerate().map(bit).sum()
}

/// The input [`bits`] made this number of.
fn input(bits: u32) -> Option<Input> {
    let mut left = bits;
    let mut next = || {
        let key = left & 1 == 1;
        left >>= 1;
        key
    };
    // In the order of `bits`: Rust evaluates fields as they are written.
    let input = Input {
        left: next(),
        right: next(),
        jump: next(),
        jump_pressed: next(),
        run: next(),
        start_pressed: next(),
        pause_pressed: next(),
        dash_pressed: next(),
        familiar_pressed: next(),
        slam_pressed: next(),
        switch_pressed: next(),
        wait_pressed: next(),
        shake_pressed: next(),
        up: next(),
        down: next(),
        back_pressed: next(),
        second: Pad {
            left: next(),
            right: next(),
            jump: next(),
            jump_pressed: next(),
            run: next(),
            dash_pressed: next(),
            familiar_pressed: next(),
            slam_pressed: next(),
        },
    };
    (left == 0).then_some(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A file of its own, gone after the test.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Scratch {
            let file = format!("nicolo-tape-{name}-{}", std::process::id());
            let scratch = Scratch(std::env::temp_dir().join(file));
            let _ = std::fs::remove_file(&scratch.0);
            scratch
        }

        fn text(&self) -> String {
            std::fs::read_to_string(&self.0).unwrap()
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn header(begin: Begin) -> Header {
        Header {
            commit: "abc".into(),
            system: "here".into(),
            setup: Setup {
                begin,
                ..Setup::default()
            },
        }
    }

    const RIGHT: u32 = 2;

    /// Plays `frames` frames of two steps, and returns the game as it ended.
    fn play(tape: &mut Tape, header: &Header, frames: usize) -> Game {
        let mut game = header.setup.game();
        for _ in 0..frames {
            let right = input(RIGHT).unwrap();
            for _ in 0..2 {
                game.step(&right);
                tape.step(&right);
            }
            tape.frame(1.0 / 60.0, &game).unwrap();
        }
        game
    }

    #[test]
    fn every_key_has_a_bit_of_its_own() {
        let mut seen = std::collections::HashSet::new();
        for bit in 0..24 {
            let one = input(1 << bit).unwrap();
            assert_eq!(bits(&one), 1 << bit);
            assert!(seen.insert(format!("{one:?}")));
        }
        assert!(input(1 << 24).is_none());
        assert!(input(RIGHT).unwrap().right);
    }

    #[test]
    fn a_part_replays_to_the_hashes_written() {
        let scratch = Scratch::new("replay");
        let header = header(Begin::Level(0, 0));
        let mut tape = Tape::open(&scratch.0, &header).unwrap();
        let game = play(&mut tape, &header, 200);
        tape.close(&game).unwrap();
        let session = Session::load(&scratch.0).unwrap();
        let part = &session.parts[0];
        assert_eq!(part.header, header);
        assert!(part.closed);
        assert_eq!(part.hashes.len(), 4, "one a second, and the end");
        let mut last = 0;
        assert_eq!(part.replay(|_, game, _| last = game.state_hash()), None);
        assert_eq!(last, game.state_hash());
    }

    #[test]
    fn another_game_is_noticed_from_the_next_hash_on() {
        let scratch = Scratch::new("parted");
        let header = header(Begin::Level(0, 0));
        let mut tape = Tape::open(&scratch.0, &header).unwrap();
        play(&mut tape, &header, 200);
        let mut part = Session::load(&scratch.0).unwrap().parts.remove(0);
        part.frames[70].steps[0].right = false;
        assert_eq!(part.replay(|_, _, _| ()), Some(240));
        // Cut short, the hashes left over have nothing to agree with.
        let mut part = Session::load(&scratch.0).unwrap().parts.remove(0);
        part.frames.truncate(100);
        assert_eq!(part.replay(|_, _, _| ()), Some(240));
    }

    #[test]
    fn a_line_cut_short_is_left_out_and_then_replaced() {
        let scratch = Scratch::new("cut");
        let title = header(Begin::Title);
        let mut tape = Tape::open(&scratch.0, &title).unwrap();
        play(&mut tape, &title, 3);
        let whole = scratch.text();
        // Killed while writing the last frame, at any byte of it.
        let last = whole[..whole.len() - 1].rfind('\n').unwrap() + 1;
        for cut in last..whole.len() {
            std::fs::write(&scratch.0, &whole[..cut]).unwrap();
            let session = Session::load(&scratch.0).unwrap();
            assert_eq!(session.parts[0].frames.len(), 2, "cut at {cut}");
            assert!(!session.parts[0].closed);
        }
        let second = header(Begin::Run(9));
        drop(tape);
        drop(Tape::open(&scratch.0, &second).unwrap());
        let session = Session::load(&scratch.0).unwrap();
        assert_eq!(session.parts.len(), 2);
        assert_eq!(session.parts[0].frames.len(), 2);
        assert_eq!(session.parts[1].header, second);
    }

    #[test]
    fn a_launch_cut_short_takes_nothing_with_it() {
        let scratch = Scratch::new("header");
        let title = header(Begin::Title);
        let mut tape = Tape::open(&scratch.0, &title).unwrap();
        play(&mut tape, &title, 3);
        drop(tape);
        let before = scratch.text();
        drop(Tape::open(&scratch.0, &title).unwrap());
        let after = scratch.text();
        for cut in before.len()..after.len() {
            let session = Session::parse(&after[..cut]).unwrap();
            assert_eq!(session.parts.len(), 1, "cut at {cut}");
        }
        // Started again after it: the first part, and this one.
        std::fs::write(&scratch.0, &after[..before.len() + 50]).unwrap();
        drop(Tape::open(&scratch.0, &title).unwrap());
        assert_eq!(scratch.text(), after);
    }

    #[test]
    fn two_games_do_not_write_in_one_file() {
        let scratch = Scratch::new("two");
        let title = header(Begin::Title);
        let tape = Tape::open(&scratch.0, &title).unwrap();
        assert!(Tape::open(&scratch.0, &title).is_err());
        drop(tape);
        assert!(Tape::open(&scratch.0, &title).is_ok());
    }

    #[test]
    fn what_is_around_a_frame_is_kept_with_it() {
        let scratch = Scratch::new("around");
        let title = header(Begin::Title);
        let mut tape = Tape::open(&scratch.0, &title).unwrap();
        let game = title.setup.game();
        let window = Window {
            width: 1280.0,
            height: 720.0,
            volume: 0.8,
            calm: false,
        };
        tape.window(window);
        tape.frame(0.5, &game).unwrap();
        tape.window(window);
        tape.begin(Begin::OwnRun(42));
        tape.mark(Mark::Bad);
        tape.frame(f32::NAN, &game).unwrap();
        let frames = Session::load(&scratch.0).unwrap().parts.remove(0).frames;
        let first = Frame {
            micros: 500_000,
            window: Some(window),
            ..Frame::default()
        };
        let second = Frame {
            begin: Some(Begin::OwnRun(42)),
            marks: vec![Mark::Bad],
            ..Frame::default()
        };
        assert_eq!(frames, [first, second]);
    }

    #[test]
    fn answers_are_kept_as_they_were_typed() {
        let scratch = Scratch::new("answers");
        let title = header(Begin::Title);
        drop(Tape::open(&scratch.0, &title).unwrap());
        let questions = ["When?", "What?", "And then?"].map(String::from);
        let typed = "  = the *bats*,\tà gauche\r\n\n";
        let mut screen = Vec::new();
        ask(&scratch.0, &questions, typed.as_bytes(), &mut screen).unwrap();
        let session = Session::load(&scratch.0).unwrap();
        let answer = |i: usize| (session.answers[i].0.as_str(), session.answers[i].1.as_str());
        assert_eq!(answer(0), ("When?", "= the *bats*, à gauche"));
        // An empty line, and a terminal that was closed.
        assert_eq!(answer(1), ("What?", ""));
        assert_eq!(answer(2), ("And then?", ""));
        assert_eq!(session.parts.len(), 1);
        assert!(String::from_utf8(screen).unwrap().contains("What?"));

        // Killed at any byte of all this.
        let whole = std::fs::read(&scratch.0).unwrap();
        let played = whole.windows(4).position(|w| w == b"\ngo\n").unwrap() + 4;
        for cut in played..whole.len() {
            std::fs::write(&scratch.0, &whole[..cut]).unwrap();
            let session = Session::load(&scratch.0).unwrap();
            assert_eq!(session.parts.len(), 1, "cut at {cut}");
        }
        let nowhere = ask(Path::new("nowhere"), &questions, &[][..], io::sink());
        assert!(nowhere.is_err(), "nobody played it");
    }

    #[test]
    fn nonsense_is_an_error_that_names_its_line() {
        for (text, line) in [
            ("f 1\n", "line 1"),
            ("part 99\ngo\n", "line 1"),
            ("part 1\n> commit = 3\ngo\n", "line 1"),
            ("? why\n= because\nhello\n", "line 3"),
        ] {
            let err = Session::parse(text).unwrap_err();
            assert!(err.starts_with(line), "{text:?}: {err}");
        }
        assert_eq!(Session::parse(""), Ok(Session::default()));
        // Of another version, say.
        let scratch = Scratch::new("level");
        let nowhere = header(Begin::Level(0, 99));
        drop(Tape::open(&scratch.0, &nowhere).unwrap());
        assert!(Session::load(&scratch.0).is_err());
    }
}
