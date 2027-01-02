//! Command-line options. Parsed by hand from `std::env::args`: a handful of
//! flags does not need a dependency.

use nicolo_bros::game::{lab, Character};
use nicolo_bros::playtest::Moment;
use std::path::PathBuf;

/// What the player (or a headless check) asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// No sound device is opened at all (`Audio::silent`).
    pub mute: bool,
    /// Quit after this many rendered frames. Each such frame advances the
    /// game by exactly 1/60 s, so a run is the same on any machine.
    pub frames: Option<u64>,
    /// What chance has in store; another every time when left out.
    pub seed: Option<u64>,
    /// With `frames`: save the last frame here as a PNG.
    pub screenshot: Option<PathBuf>,
    /// With `frames`: save every frame and the sound in this folder.
    pub record: Option<PathBuf>,
    /// Begin on the Playing screen instead of the title.
    pub start: bool,
    /// `--run`: begin a fate run, that of `seed` if given.
    pub run: bool,
    /// `--fate`: the campaign with fate and opponents who learn, where it has them.
    pub fate: bool,
    /// `--daily`: begin today's fate run.
    pub daily: bool,
    /// The built-in bot plays (and `start` is implied): a demo, and the
    /// source of the README's gameplay screenshots.
    pub autoplay: bool,
    /// `--map`: begin on the world map.
    pub map: bool,
    /// `--level W-L` (`1-2`, `3-star`): begin in this level, open or not.
    pub level: Option<String>,
    /// `--lab NAME`: begin in this room outside the campaign.
    pub lab: Option<String>,
    /// `--new-game`: forget the save and start over.
    pub new_game: bool,
    /// `--save PATH`: the save file to use instead of the usual one.
    pub save: Option<PathBuf>,
    /// `--calm`: no shaking, flashing or bending of the picture.
    pub calm: bool,
    /// `--character NAME`: who plays (the title screen's pick otherwise).
    pub character: Option<Character>,
    /// `--both`: the other hero comes along.
    pub both: bool,
    /// Both heroes, a player each.
    pub two_players: bool,
    /// `--playtest NAME`: record what is played in the session of this name.
    pub playtest: Option<String>,
    /// `--ask QUESTION`, several times: ask these about that session, and do not play.
    pub ask: Vec<String>,
    /// `--clip FILE --at MOMENT`: show a recorded session again from just before a moment.
    pub clip: Option<(PathBuf, Moment)>,
}

/// What to do.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)] // There is one, and it is not kept.
pub enum Command {
    Run(Options),
    /// `--report FILE`: say what happened in a recorded session.
    Report(PathBuf),
    Help,
}

/// A command line that does not parse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CliError {
    Unknown(String),
    MissingValue(&'static str),
    BadFrames(String),
    BadSeed(String),
    ScreenshotNeedsFrames,
    RecordNeedsFrames,
    RunStartsElsewhere,
    DayHasItsSeed,
    BadCharacter(String),
    BadLevel(String),
    BadLab(String),
    BadSession(String),
    AskAboutWhat,
    TooManyQuestions,
    BadMoment(String),
    ClipNeedsMoment,
    ClipIsPlayed,
}

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CliError::Unknown(arg) => write!(f, "unknown argument {arg:?}"),
            CliError::MissingValue(flag) => write!(f, "{flag} needs a value"),
            CliError::BadFrames(value) => {
                write!(
                    f,
                    "--frames wants a whole number of at least 1, not {value:?}"
                )
            }
            CliError::BadSeed(value) => write!(f, "--seed wants a whole number, not {value:?}"),
            CliError::BadCharacter(value) => {
                write!(f, "--character wants nico or lola, not {value:?}")
            }
            CliError::BadLevel(value) => {
                write!(f, "--level wants a level like 1-2 or 3-star, not {value:?}")
            }
            CliError::BadLab(value) => {
                let known: Vec<_> = lab::names().collect();
                write!(f, "--lab wants one of {}, not {value:?}", known.join(", "))
            }
            CliError::BadSession(value) => write!(
                f,
                "--playtest wants a name of letters, digits and dashes, not {value:?}"
            ),
            CliError::AskAboutWhat => write!(f, "--ask needs --playtest (the session it is about)"),
            CliError::TooManyQuestions => {
                write!(f, "--ask: {MAX_QUESTIONS} questions are enough for anybody")
            }
            CliError::BadMoment(value) => write!(
                f,
                "--at wants a moment as the report writes it, like 2/480, not {value:?}"
            ),
            CliError::ClipNeedsMoment => write!(f, "--clip and --at go together"),
            CliError::ClipIsPlayed => write!(
                f,
                "--clip shows what was played: it goes with --frames, --record, --screenshot \
                 and --mute only"
            ),
            CliError::RunStartsElsewhere => write!(
                f,
                "--run and --daily do not go with --start, --level, --lab or --map"
            ),
            CliError::DayHasItsSeed => write!(f, "--daily has its own seed: use --run --seed N"),
            CliError::RecordNeedsFrames => {
                write!(f, "--record needs --frames (how long to record)")
            }
            CliError::ScreenshotNeedsFrames => {
                write!(
                    f,
                    "--screenshot needs --frames (the frame to save is the last one)"
                )
            }
        }
    }
}

/// More would not be answered.
const MAX_QUESTIONS: usize = 4;

/// The help text.
pub const USAGE: &str = "\
NicoloBros: an original 2D side-scrolling platformer.

USAGE:
    nicolo_bros [OPTIONS]

OPTIONS:
    --mute               Never open an audio device (no sound at all)
    --start              Begin on the first level instead of the title
    --level W-L          Begin in this level: 1-2, 3-star... (implies --start)
    --lab NAME           Begin in a room outside the campaign: momentum, duo, fate,
                         king
    --run                Begin a fate run: rooms drawn from a seed
    --fate               Play the campaign with zones, bets and opponents who learn
    --daily              Begin the fate run of the day, the same for everybody
    --seed N             The same chance every time (fate and king labs, fate run,
                         campaign with --fate)
    --map                Begin on the world map
    --autoplay           A built-in bot plays the level (implies --start)
    --new-game           Start the campaign over (fate runs are kept)
    --save PATH          Use this save file instead of the usual one
    --calm               No shaking, flashing or bending of the picture
    --character NAME     Play as nico (default) or lola (Lola dashes, has a cat)
    --both               The other hero comes along
    --two-players        Both heroes, a player each on one keyboard
    --playtest NAME      Record what you play in docs/phase-8/sessions/NAME.session
    --ask QUESTION       With --playtest: ask this in the terminal about that session,
                         instead of playing. Up to 4 times
    --report FILE        Say what happened in a recorded session, and do nothing else
    --clip FILE          Show a recorded session again, from 5 s before the moment that
                         --at gives
    --at PART/STEP       The moment, as the report writes it: 2/480
    --frames N           Quit after N frames; each advances the game 1/60 s
    --screenshot PATH    With --frames: save the last frame as a PNG
    --record DIR         With --frames: save every frame and the sound there
    -h, --help           Print this help

    With --start, --level, --lab, --autoplay or --frames nothing is read from the usual save
    or written to it. Otherwise --run and --daily keep how the run went, and nothing
    else, unless the window is closed before it ends.

CONTROLS:
    Left/Right, A/D      Move            Shift or X        Run
    Space, Z, W, Up      Jump            C                 Dash (Lola)
    Arrows, WASD         Walk the map    Backspace         Leave (paused)
    Enter                Start / confirm V                 Send the cat (Lola)
    Down, in the air     Slam (Nico)     Q or Tab          Play the other hero
    Esc or P             Pause           E                 Other hero: wait, or come
    M                    Mute
    - and =              Volume down / up F                 Calmer effects
    G and B              With --playtest: this was good, this was bad

    Two players: the first has A D W S, left Shift, C and V; the second the arrows,
    right Shift, right Ctrl or . (dash) and / or , (cat).
";

/// Parses the arguments after the program name.
pub fn parse<I>(args: I) -> Result<Command, CliError>
where
    I: IntoIterator<Item = String>,
{
    let mut options = Options::default();
    let (mut clip, mut at) = (None, None);
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let (flag, inline) = match arg.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => {
                (flag.to_owned(), Some(value.to_owned()))
            }
            _ => (arg.clone(), None),
        };
        match flag.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "--report" => {
                let value = inline
                    .or_else(|| args.next())
                    .filter(|v| !v.is_empty())
                    .ok_or(CliError::MissingValue("--report"))?;
                return Ok(Command::Report(PathBuf::from(value)));
            }
            "--mute" if inline.is_none() => options.mute = true,
            "--start" if inline.is_none() => options.start = true,
            "--autoplay" if inline.is_none() => options.autoplay = true,
            "--map" if inline.is_none() => options.map = true,
            "--run" if inline.is_none() => options.run = true,
            "--fate" if inline.is_none() => options.fate = true,
            "--daily" if inline.is_none() => options.daily = true,
            "--calm" if inline.is_none() => options.calm = true,
            "--new-game" if inline.is_none() => options.new_game = true,
            "--level" => {
                let value = inline
                    .or_else(|| args.next())
                    .ok_or(CliError::MissingValue("--level"))?;
                let well_formed = value.split_once('-').is_some_and(|(world, level)| {
                    world.parse::<u32>().is_ok() && !level.is_empty()
                });
                if !well_formed {
                    return Err(CliError::BadLevel(value));
                }
                options.level = Some(value);
            }
            "--lab" => {
                let value = inline
                    .or_else(|| args.next())
                    .ok_or(CliError::MissingValue("--lab"))?;
                if !lab::names().any(|name| name == value) {
                    return Err(CliError::BadLab(value));
                }
                options.lab = Some(value);
            }
            "--save" => {
                let value = inline
                    .or_else(|| args.next())
                    .filter(|v| !v.is_empty())
                    .ok_or(CliError::MissingValue("--save"))?;
                options.save = Some(PathBuf::from(value));
            }
            "--character" => {
                let value = inline
                    .or_else(|| args.next())
                    .ok_or(CliError::MissingValue("--character"))?;
                let found = Character::ALL
                    .into_iter()
                    .find(|c| c.name().eq_ignore_ascii_case(&value));
                options.character = Some(found.ok_or(CliError::BadCharacter(value))?);
            }
            "--playtest" => {
                let value = inline
                    .or_else(|| args.next())
                    .ok_or(CliError::MissingValue("--playtest"))?;
                let plain = |c: char| c.is_ascii_alphanumeric() || c == '-';
                if value.is_empty() || !value.chars().all(plain) {
                    return Err(CliError::BadSession(value));
                }
                options.playtest = Some(value);
            }
            "--ask" => {
                let value = inline
                    .or_else(|| args.next())
                    .ok_or(CliError::MissingValue("--ask"))?;
                options.ask.push(value);
            }
            "--clip" => {
                let value = inline
                    .or_else(|| args.next())
                    .filter(|v| !v.is_empty())
                    .ok_or(CliError::MissingValue("--clip"))?;
                clip = Some(PathBuf::from(value));
            }
            "--at" => {
                let value = inline
                    .or_else(|| args.next())
                    .ok_or(CliError::MissingValue("--at"))?;
                let moment = value.parse().map_err(|_| CliError::BadMoment(value))?;
                at = Some(moment);
            }
            "--both" if inline.is_none() => options.both = true,
            "--two-players" if inline.is_none() => options.two_players = true,
            "--frames" => {
                let value = inline
                    .or_else(|| args.next())
                    .ok_or(CliError::MissingValue("--frames"))?;
                let frames = value
                    .parse::<u64>()
                    .ok()
                    .filter(|n| *n >= 1)
                    .ok_or(CliError::BadFrames(value))?;
                options.frames = Some(frames);
            }
            "--seed" => {
                let value = inline
                    .or_else(|| args.next())
                    .ok_or(CliError::MissingValue("--seed"))?;
                let seed = value.parse().map_err(|_| CliError::BadSeed(value))?;
                options.seed = Some(seed);
            }
            "--record" => {
                let value = inline
                    .or_else(|| args.next())
                    .filter(|v| !v.is_empty())
                    .ok_or(CliError::MissingValue("--record"))?;
                options.record = Some(PathBuf::from(value));
            }
            "--screenshot" => {
                let value = inline
                    .or_else(|| args.next())
                    .filter(|v| !v.is_empty())
                    .ok_or(CliError::MissingValue("--screenshot"))?;
                options.screenshot = Some(PathBuf::from(value));
            }
            _ => return Err(CliError::Unknown(arg)),
        }
    }
    if clip.is_some() != at.is_some() {
        return Err(CliError::ClipNeedsMoment);
    }
    options.clip = clip.zip(at);
    let shown = Options {
        clip: options.clip.clone(),
        frames: options.frames,
        record: options.record.clone(),
        screenshot: options.screenshot.clone(),
        mute: options.mute,
        ..Options::default()
    };
    if options.clip.is_some() && options != shown {
        return Err(CliError::ClipIsPlayed);
    }
    if options.screenshot.is_some() && options.frames.is_none() {
        return Err(CliError::ScreenshotNeedsFrames);
    }
    if options.record.is_some() && options.frames.is_none() {
        return Err(CliError::RecordNeedsFrames);
    }
    if !options.ask.is_empty() && options.playtest.is_none() {
        return Err(CliError::AskAboutWhat);
    }
    if options.ask.len() > MAX_QUESTIONS {
        return Err(CliError::TooManyQuestions);
    }
    let in_a_level = options.start || options.level.is_some();
    let elsewhere = in_a_level || options.lab.is_some() || options.map;
    if (options.run || options.daily) && elsewhere {
        return Err(CliError::RunStartsElsewhere);
    }
    if options.daily && options.seed.is_some() {
        return Err(CliError::DayHasItsSeed);
    }
    Ok(Command::Run(options))
}

impl Options {
    /// Where to keep the progress: the file asked for, else the usual one,
    /// unless this run is a demo or a check that must leave it alone.
    pub fn save_path(&self, usual: Option<PathBuf>) -> Option<PathBuf> {
        let aside = self.start
            || self.autoplay
            || self.level.is_some()
            || self.lab.is_some()
            || self.frames.is_some();
        self.save.clone().or(usual.filter(|_| !aside))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_fate_run_starts_in_one_place_from_one_seed() {
        for mode in ["--run", "--daily"] {
            assert!(parse(args(&[mode, "--both", "--autoplay"])).is_ok());
            for other in ["--start", "--map", "--level=1-2", "--lab=duo"] {
                let refused = Err(CliError::RunStartsElsewhere);
                assert_eq!(parse(args(&[mode, other])), refused, "{mode} {other}");
            }
        }
        assert!(parse(args(&["--run", "--seed", "3"])).is_ok());
        let both = parse(args(&["--daily", "--seed", "3"]));
        assert_eq!(both, Err(CliError::DayHasItsSeed));
    }

    #[test]
    fn no_arguments_is_a_normal_run() {
        assert_eq!(parse(args(&[])), Ok(Command::Run(Options::default())));
    }

    #[test]
    fn every_flag_parses_in_both_spellings() {
        let expected = Options {
            mute: true,
            frames: Some(240),
            screenshot: Some(PathBuf::from("/tmp/x.png")),
            start: true,
            autoplay: false,
            ..Options::default()
        };
        let spaced = args(&[
            "--mute",
            "--frames",
            "240",
            "--start",
            "--screenshot",
            "/tmp/x.png",
        ]);
        assert_eq!(parse(spaced), Ok(Command::Run(expected.clone())));
        let joined = args(&[
            "--start",
            "--frames=240",
            "--screenshot=/tmp/x.png",
            "--mute",
        ]);
        assert_eq!(parse(joined), Ok(Command::Run(expected)));
    }

    #[test]
    fn character_takes_a_known_name_in_both_spellings() {
        let lola = Options {
            character: Some(Character::Lola),
            ..Options::default()
        };
        assert_eq!(
            parse(args(&["--character", "lola"])),
            Ok(Command::Run(lola.clone()))
        );
        assert_eq!(parse(args(&["--character=Lola"])), Ok(Command::Run(lola)));
        assert_eq!(
            parse(args(&["--character", "bob"])),
            Err(CliError::BadCharacter("bob".into()))
        );
        assert_eq!(
            parse(args(&["--character"])),
            Err(CliError::MissingValue("--character"))
        );
    }

    #[test]
    fn level_save_and_new_game() {
        let expected = Options {
            level: Some("3-star".into()),
            new_game: true,
            save: Some(PathBuf::from("/tmp/s.toml")),
            ..Options::default()
        };
        assert_eq!(
            parse(args(&[
                "--level=3-star",
                "--new-game",
                "--save",
                "/tmp/s.toml"
            ])),
            Ok(Command::Run(expected))
        );
        for bad in ["3", "-1", "one-2", "1-"] {
            assert_eq!(
                parse(args(&["--level", bad])),
                Err(CliError::BadLevel(bad.into()))
            );
        }
    }

    #[test]
    fn demos_and_checks_leave_the_usual_save_alone() {
        let usual = Some(PathBuf::from("/home/n/save.toml"));
        assert_eq!(Options::default().save_path(usual.clone()), usual);
        for (run, daily) in [(true, false), (false, true)] {
            let options = Options {
                run,
                daily,
                ..Options::default()
            };
            assert_eq!(options.save_path(usual.clone()), usual, "its archive");
        }
        let demo = |options: Options| options.save_path(usual.clone());
        for options in [
            Options {
                start: true,
                ..Options::default()
            },
            Options {
                autoplay: true,
                ..Options::default()
            },
            Options {
                level: Some("1-1".into()),
                ..Options::default()
            },
            Options {
                lab: Some("momentum".into()),
                ..Options::default()
            },
            Options {
                frames: Some(1),
                ..Options::default()
            },
        ] {
            assert_eq!(demo(options), None);
        }
        let asked = Options {
            frames: Some(1),
            save: Some(PathBuf::from("/tmp/s.toml")),
            ..Options::default()
        };
        assert_eq!(demo(asked), Some(PathBuf::from("/tmp/s.toml")));
    }

    #[test]
    fn both_heroes_is_a_plain_flag() {
        let expected = Options {
            character: Some(Character::Lola),
            both: true,
            ..Options::default()
        };
        assert_eq!(
            parse(args(&["--character", "lola", "--both"])),
            Ok(Command::Run(expected))
        );
        assert_eq!(
            parse(args(&["--both=yes"])),
            Err(CliError::Unknown("--both=yes".into()))
        );
    }

    #[test]
    fn autoplay_is_a_plain_flag() {
        let expected = Options {
            autoplay: true,
            character: None,
            frames: Some(10),
            ..Options::default()
        };
        assert_eq!(
            parse(args(&["--autoplay", "--frames", "10"])),
            Ok(Command::Run(expected))
        );
        assert_eq!(
            parse(args(&["--autoplay=yes"])),
            Err(CliError::Unknown("--autoplay=yes".into()))
        );
        assert!(USAGE.contains("--autoplay"));
    }

    #[test]
    fn help_wins() {
        assert_eq!(parse(args(&["--mute", "-h"])), Ok(Command::Help));
        assert_eq!(parse(args(&["--help"])), Ok(Command::Help));
    }

    #[test]
    fn bad_input_is_an_error_not_a_panic() {
        assert_eq!(
            parse(args(&["--fly"])),
            Err(CliError::Unknown("--fly".into()))
        );
        assert_eq!(
            parse(args(&["--mute=yes"])),
            Err(CliError::Unknown("--mute=yes".into()))
        );
        assert_eq!(
            parse(args(&["--frames"])),
            Err(CliError::MissingValue("--frames"))
        );
        assert_eq!(
            parse(args(&["--frames", "lots"])),
            Err(CliError::BadFrames("lots".into()))
        );
        assert_eq!(
            parse(args(&["--frames", "0"])),
            Err(CliError::BadFrames("0".into()))
        );
        assert_eq!(
            parse(args(&["--frames", "-3"])),
            Err(CliError::BadFrames("-3".into()))
        );
        assert_eq!(
            parse(args(&["--screenshot"])),
            Err(CliError::MissingValue("--screenshot"))
        );
        assert_eq!(
            parse(args(&["--screenshot", "a.png"])),
            Err(CliError::ScreenshotNeedsFrames)
        );
        assert_eq!(
            parse(args(&["--lab", "atlantis"])),
            Err(CliError::BadLab("atlantis".into()))
        );
        assert_eq!(
            parse(args(&["--lab", "momentum"])),
            Ok(Command::Run(Options {
                lab: Some("momentum".into()),
                ..Options::default()
            }))
        );
        assert_eq!(parse(args(&["--ask", "a?"])), Err(CliError::AskAboutWhat));
        let report = parse(args(&["--report", "a.session"]));
        assert_eq!(report, Ok(Command::Report("a.session".into())));
        let asked = |n| parse([args(&["--playtest=a"]), vec!["--ask=b?".into(); n]].concat());
        assert!(matches!(asked(4), Ok(Command::Run(o)) if o.ask.len() == 4));
        assert_eq!(asked(5), Err(CliError::TooManyQuestions));
        let clip = |rest: &[&str]| parse(args(&[&["--clip", "a", "--at", "2/480"], rest].concat()));
        assert!(matches!(clip(&["--mute"]), Ok(Command::Run(o)) if o.clip.is_some()));
        assert_eq!(clip(&["--both"]), Err(CliError::ClipIsPlayed));
        assert_eq!(parse(args(&["--clip=a"])), Err(CliError::ClipNeedsMoment));
        for at in ["480", "0/480", "1/x"] {
            assert_eq!(
                parse(args(&["--at", at])),
                Err(CliError::BadMoment(at.into()))
            );
        }
        for name in ["", "../up", "a b"] {
            assert_eq!(
                parse(args(&["--playtest", name])),
                Err(CliError::BadSession(name.into()))
            );
        }
        assert_eq!(
            parse(args(&["--playtest=1-movement"])),
            Ok(Command::Run(Options {
                playtest: Some("1-movement".into()),
                ..Options::default()
            }))
        );
        assert_eq!(
            parse(args(&["--record", "a"])),
            Err(CliError::RecordNeedsFrames)
        );
    }

    #[test]
    fn calm_and_record() {
        let asked = Options {
            calm: true,
            record: Some("out".into()),
            frames: Some(5),
            ..Options::default()
        };
        assert_eq!(
            parse(args(&["--calm", "--record", "out", "--frames=5"])),
            Ok(Command::Run(asked))
        );
        assert!(USAGE.contains("--calm") && USAGE.contains("--record"));
    }

    #[test]
    fn errors_explain_themselves() {
        let text = CliError::ScreenshotNeedsFrames.to_string();
        assert!(text.contains("--frames"));
        assert!(USAGE.contains("--screenshot"));
    }

    #[test]
    fn a_seed_is_any_whole_number() {
        let expected = Options {
            seed: Some(7),
            ..Options::default()
        };
        assert_eq!(parse(args(&["--seed", "7"])), Ok(Command::Run(expected)));
        assert_eq!(
            parse(args(&["--seed=-1"])),
            Err(CliError::BadSeed("-1".into()))
        );
    }

    #[test]
    fn two_players_is_a_plain_flag() {
        let expected = Options {
            two_players: true,
            ..Options::default()
        };
        assert_eq!(parse(args(&["--two-players"])), Ok(Command::Run(expected)));
    }
}
