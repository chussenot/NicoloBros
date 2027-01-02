//! Headless tests: the embedded cues as `build.rs` rendered them, and the
//! director's commands played by the real band (Sonomorph's mixer and the
//! layered music) with no device behind it.

use sonomorph::chip8::{mulaw, Command, MixerConfig, Sound};

use super::director::{Commands, Director, LAND_HEAVY_SPEED, LAND_MIN_SPEED, PAUSED_MUSIC_LEVEL};
use super::*;
use crate::events::{GameEvent, Screen};
use crate::game::Character;

/// The rate the test mixer writes at: the cues' own, so a frame is a sample.
const RATE: u32 = SAMPLE_RATE;

/// The director and a mixer that hears everything it says.
struct Rig {
    director: Director,
    mixer: Band,
}

impl Rig {
    fn new(settings: AudioSettings) -> Self {
        let director = Director::new(settings);
        let mut mixer = Band::new(mixer_config(), RATE, Clock::default());
        for command in director.start() {
            mixer.apply(Order::Mix(command));
        }
        Self { director, mixer }
    }

    fn apply(&mut self, commands: Commands) -> Commands {
        for &command in &commands {
            self.mixer.apply(Order::Mix(command));
        }
        commands
    }

    fn screen(&mut self, screen: Screen) -> Commands {
        let commands = self.director.screen(screen);
        self.apply(commands)
    }

    fn event(&mut self, event: GameEvent) -> Commands {
        let commands = self.director.event(&event);
        self.apply(commands)
    }

    fn toggle_mute(&mut self) -> Commands {
        let commands = self.director.toggle_mute();
        self.apply(commands)
    }

    fn set_volume(&mut self, volume: f32) -> Commands {
        let commands = self.director.set_volume(volume);
        self.apply(commands)
    }

    /// Renders `secs` of stereo and returns its RMS.
    fn render(&mut self, secs: f32) -> f32 {
        let frames = (secs * RATE as f32) as usize;
        let mut sum = 0.0f64;
        let mut buffer = vec![0.0f32; 2 * 512];
        let mut done = 0;
        while done < frames {
            let n = (frames - done).min(512);
            let out = &mut buffer[..2 * n];
            self.mixer.render(out, 2);
            sum += out
                .iter()
                .map(|&s| f64::from(s) * f64::from(s))
                .sum::<f64>();
            done += n;
        }
        (sum / (2 * frames.max(1)) as f64).sqrt() as f32
    }
}

fn decoded(cue: Cue) -> Vec<f32> {
    cue.pcm().iter().map(|&b| mulaw::sample(b)).collect()
}

fn plays(commands: &Commands, cue: Cue) -> usize {
    commands
        .iter()
        .filter(|c| matches!(c, Command::Play { sound, .. } if *sound == cue))
        .count()
}

fn music_commands(commands: &Commands) -> Vec<Option<Cue>> {
    commands
        .iter()
        .filter_map(|c| match c {
            Command::Music(track) => Some(*track),
            _ => None,
        })
        .collect()
}

const LOOPS: [Cue; 6] = [
    Cue::Title,
    Cue::Level,
    Cue::Map,
    Cue::Caverns,
    Cue::Glacier,
    Cue::Boss,
];

const EFFECTS: [Cue; 14] = [
    Cue::Pluck,
    Cue::Chime,
    Cue::BossHit,
    Cue::BossDown,
    Cue::Meow,
    Cue::Swipe,
    Cue::Jump,
    Cue::Dash,
    Cue::Land,
    Cue::Coin,
    Cue::Stomp,
    Cue::Hurt,
    Cue::Die,
    Cue::Checkpoint,
];

// --- The cues as rendered -------------------------------------------------

#[test]
fn build_rs_renders_at_the_rate_the_mixer_reads() {
    assert_eq!(mixer_config().sample_rate, SAMPLE_RATE as f32);
    // build.rs's SAMPLE_RATE is Sonomorph's default: one rate everywhere.
    assert_eq!(MixerConfig::default().sample_rate, 22_050.0);
}

#[test]
fn every_cue_is_embedded_and_audible() {
    for cue in Cue::ALL {
        let samples = decoded(cue);
        assert!(!samples.is_empty(), "{cue:?} is empty");
        let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt();
        // A loop's cue is only its base layer: it need not fill the room.
        let floor = if cue.kind() == CueKind::Music {
            0.15
        } else {
            0.25
        };
        assert!(peak > floor, "{cue:?} peaks at {peak}");
        assert!(rms > 0.02, "{cue:?} has an RMS of {rms}");
        assert!(peak < 0.99, "{cue:?} reaches full scale: {peak}");
    }
}

#[test]
fn effects_are_short_and_each_within_its_budget() {
    let budget = |cue: Cue| match cue {
        Cue::Jump => 0.2,
        Cue::Dash => 0.25,
        Cue::Pluck | Cue::Chime => 0.6,
        Cue::Meow => 0.35,
        Cue::Swipe => 0.2,
        Cue::Land => 0.15,
        Cue::Coin => 0.45,
        Cue::Stomp => 0.2,
        Cue::Hurt => 0.35,
        Cue::Die => 1.3,
        Cue::Checkpoint => 0.8,
        Cue::BossHit => 0.5,
        Cue::BossDown => 1.6,
        _ => unreachable!(),
    };
    for cue in EFFECTS {
        assert_eq!(cue.kind(), CueKind::Effect);
        let secs = cue.seconds();
        assert!(secs <= budget(cue), "{cue:?}: {secs:.3}s");
        assert!(secs > 0.04, "{cue:?}: only {secs:.3}s");
    }
    for cue in [Cue::LevelClear, Cue::GameOver] {
        assert_eq!(cue.kind(), CueKind::Stinger);
        let secs = cue.seconds();
        assert!((2.0..=4.0).contains(&secs), "{cue:?}: {secs:.3}s");
    }
}

#[test]
fn loops_keep_their_exact_length_and_outlast_everything_else() {
    // build.rs must never trim a loop: its length is a whole number of bars.
    // (cue, bars of 4/4, BPM)
    for (cue, bars, bpm) in [
        (Cue::Title, 16, 120),
        (Cue::Level, 16, 150),
        (Cue::Map, 16, 120),
        (Cue::Caverns, 12, 100),
        (Cue::Glacier, 16, 120),
        (Cue::Boss, 16, 160),
    ] {
        let samples = bars * 4 * 60 * RATE as usize / bpm;
        let score = cue.score().expect("a loop has a score");
        assert_eq!(score.bpm, bpm as f32, "{cue:?}");
        for layer in score.layers.iter().filter(|l| !l.is_empty()) {
            assert_eq!(layer.len(), samples, "{cue:?}");
        }
        assert!(
            score.chords.is_empty() || score.chords.len() == 2 * bars,
            "{cue:?}: {} half bars of harmony",
            score.chords.len()
        );
    }
    let longest_other = Cue::ALL
        .iter()
        .filter(|c| c.kind() != CueKind::Music)
        .map(|c| c.seconds())
        .fold(0.0f32, f32::max);
    for cue in LOOPS {
        assert_eq!(cue.kind(), CueKind::Music);
        assert!(cue.seconds() > 20.0 && cue.seconds() > 5.0 * longest_other);
    }
}

#[test]
fn loops_wrap_without_a_click() {
    let layers = LOOPS.iter().flat_map(|cue| {
        let score = cue.score().expect("a loop has a score");
        score.layers.iter().enumerate().map(move |l| (cue, l))
    });
    for (cue, (layer, data)) in layers.filter(|(_, (_, data))| !data.is_empty()) {
        let s: Vec<f32> = data.iter().map(|&b| mulaw::sample(b)).collect();
        let mut steps: Vec<f32> = s.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
        steps.sort_by(f32::total_cmp);
        let typical = steps[steps.len() * 999 / 1000];
        let seam = (s[0] - s[s.len() - 1]).abs();
        assert!(
            seam <= 2.0 * typical,
            "{cue:?} {layer}: seam {seam} vs {typical}"
        );
    }
}

#[test]
fn effects_and_stingers_start_at_once_and_end_trimmed() {
    for cue in Cue::ALL.into_iter().filter(|c| c.kind() != CueKind::Music) {
        let s = decoded(cue);
        // Sounding within 5 ms: no slow attack between the event and the ear.
        let first = s.iter().position(|x| x.abs() > 0.02).unwrap();
        assert!(
            first <= RATE as usize / 200,
            "{cue:?} starts after {first} samples"
        );
        // build.rs dropped the trailing near-silence (|s| <= 256 of 32768).
        let last = *s.last().unwrap();
        assert!(last.abs() > 256.0 / 32_768.0, "{cue:?} ends on {last}");
    }
}

#[test]
fn only_the_stingers_and_the_death_hold_the_music() {
    for cue in Cue::ALL {
        let holds = matches!(cue, Cue::LevelClear | Cue::GameOver | Cue::Die);
        assert_eq!(cue.holds_music(), holds, "{cue:?}");
    }
    assert!(Cue::Hurt.priority() > Cue::Jump.priority());
    assert!(Cue::Jump.priority() > Cue::Land.priority());
}

#[test]
fn the_motif_of_the_nemesis_is_whole_and_heard() {
    let s = decoded(Cue::Grudge);
    let tail = &s[s.len() - RATE as usize / 100..];
    let loudest = tail.iter().fold(0.0f32, |most, x| most.max(x.abs()));
    assert!(loudest < 0.03, "cut at {loudest}");
    // Long before its end: what comes after is its echo.
    let said = s.iter().rposition(|x| x.abs() > 0.2).unwrap() as f32 / RATE as f32;
    assert!(said < 1.1, "{said} s");
    assert!(Cue::Grudge.priority() > Cue::Coin.priority());
    let mut director = Director::new(AudioSettings::default());
    let commands = director.event(&GameEvent::NemesisMet);
    let ducks = commands
        .iter()
        .any(|c| matches!(c, Command::Play { duck, .. } if *duck > 1.0));
    assert!(ducks, "the music makes way for it");
}

// --- Music ------------------------------------------------------------------

#[test]
fn the_title_screen_asks_for_its_music_once() {
    let mut rig = Rig::new(AudioSettings::default());
    let first = rig.screen(Screen::Title);
    let second = rig.screen(Screen::Title);
    assert_eq!(music_commands(&first), [Some(Cue::Title)]);
    assert!(
        second.is_empty(),
        "a repeated screen says nothing: {second:?}"
    );
    assert_eq!(rig.mixer.music_track(), Some(Cue::Title));
    assert!(rig.render(1.5) > 0.01, "and it is heard");
}

#[test]
fn a_screen_held_for_many_frames_sends_nothing_more() {
    let mut rig = Rig::new(AudioSettings::default());
    rig.screen(Screen::Playing);
    for _ in 0..600 {
        assert!(rig.screen(Screen::Playing).is_empty());
    }
    assert_eq!(rig.mixer.music_track(), Some(Cue::Level));
}

#[test]
fn starting_the_game_switches_from_the_title_to_the_level() {
    let mut rig = Rig::new(AudioSettings::default());
    rig.screen(Screen::Title);
    rig.render(0.5);
    let commands = rig.screen(Screen::Playing);
    assert_eq!(music_commands(&commands), [Some(Cue::Level)]);
    rig.render(0.2);
    assert_eq!(rig.mixer.music_track(), Some(Cue::Level));
    assert_eq!(rig.director.music(), Some(Cue::Level));
}

#[test]
fn pausing_lowers_the_level_music_and_resuming_restores_it() {
    let mut rig = Rig::new(AudioSettings::default());
    rig.screen(Screen::Playing);
    rig.render(2.0);
    let playing = rig.render(1.0);
    let paused = rig.screen(Screen::Paused);
    assert_eq!(paused, [Command::MusicLevel(PAUSED_MUSIC_LEVEL)]);
    rig.render(1.0);
    let quiet = rig.render(1.0);
    assert!(quiet < playing * 0.6, "paused {quiet} vs playing {playing}");
    assert_eq!(
        rig.mixer.music_track(),
        Some(Cue::Level),
        "the same loop goes on"
    );
    let resumed = rig.screen(Screen::Playing);
    assert_eq!(resumed, [Command::MusicLevel(1.0)], "no restart, no cut");
}

#[test]
fn a_cleared_level_plays_its_stinger_once_whatever_reports_it() {
    // The event first, then the screen; then the reverse order.
    for event_first in [true, false] {
        let mut rig = Rig::new(AudioSettings::default());
        rig.screen(Screen::Playing);
        rig.render(0.5);
        let mut all = Vec::new();
        if event_first {
            all.extend(rig.event(GameEvent::LevelComplete));
            all.extend(rig.screen(Screen::LevelComplete));
        } else {
            all.extend(rig.screen(Screen::LevelComplete));
            all.extend(rig.event(GameEvent::LevelComplete));
        }
        assert_eq!(plays(&all, Cue::LevelClear), 1, "{all:?}");
        assert_eq!(music_commands(&all), [None], "the level music fades out");
        assert_eq!(rig.mixer.music_track(), None);
        assert_eq!(rig.mixer.voice_count(), 1);
    }
}

#[test]
fn moving_on_from_a_stinger_cuts_it_and_starts_the_next_track() {
    let mut rig = Rig::new(AudioSettings::default());
    rig.screen(Screen::Playing);
    rig.event(GameEvent::LevelComplete);
    rig.screen(Screen::LevelComplete);
    rig.render(0.5);
    assert_eq!(rig.mixer.voice_count(), 1, "the stinger is sounding");
    let commands = rig.screen(Screen::Title);
    assert_eq!(commands[0], Command::CutHeld);
    assert_eq!(music_commands(&commands), [Some(Cue::Title)]);
    rig.render(0.2);
    assert_eq!(rig.mixer.voice_count(), 0, "cut");
    assert_eq!(rig.mixer.music_track(), Some(Cue::Title));
}

#[test]
fn a_stinger_left_alone_rings_out_into_silence() {
    let mut rig = Rig::new(AudioSettings::default());
    rig.screen(Screen::Playing);
    rig.event(GameEvent::LevelComplete);
    rig.screen(Screen::LevelComplete);
    rig.render(Cue::LevelClear.seconds() + 2.0);
    assert_eq!(rig.mixer.voice_count(), 0);
    assert_eq!(rig.mixer.music_track(), None);
    assert!(rig.render(0.5) < 1e-4, "silence after the stinger");
    // The next level starts its music, and the next clear stings again.
    rig.screen(Screen::Playing);
    assert_eq!(rig.mixer.music_track(), Some(Cue::Level));
    assert_eq!(
        plays(&rig.event(GameEvent::LevelComplete), Cue::LevelClear),
        1
    );
}

#[test]
fn the_last_life_plays_the_game_over_stinger_and_not_the_death_over_it() {
    // The screen before the events: the death is not played at all.
    let mut rig = Rig::new(AudioSettings::default());
    rig.screen(Screen::Playing);
    let mut all = rig.screen(Screen::GameOver);
    all.extend(rig.event(GameEvent::PlayerDied));
    all.extend(rig.event(GameEvent::GameOver));
    assert_eq!(plays(&all, Cue::GameOver), 1);
    assert_eq!(plays(&all, Cue::Die), 0);

    // The events first: the death starts, then the stinger fades it out.
    let mut rig = Rig::new(AudioSettings::default());
    rig.screen(Screen::Playing);
    assert_eq!(plays(&rig.event(GameEvent::PlayerDied), Cue::Die), 1);
    let over = rig.event(GameEvent::GameOver);
    assert_eq!(over[0], Command::CutHeld);
    assert_eq!(plays(&over, Cue::GameOver), 1);
    assert!(rig.screen(Screen::GameOver).is_empty(), "already stung");
    rig.render(0.2);
    assert_eq!(rig.mixer.voice_count(), 1, "only the stinger is left");
    assert_eq!(rig.mixer.music_track(), None);
}

#[test]
fn a_death_with_lives_left_ducks_the_music_and_keeps_it() {
    let mut rig = Rig::new(AudioSettings::default());
    rig.screen(Screen::Playing);
    let commands = rig.event(GameEvent::PlayerDied);
    assert!(matches!(
        commands[..],
        [Command::Play { sound: Cue::Die, duck, .. }] if duck > 0.5
    ));
    assert!(music_commands(&commands).is_empty());
    rig.render(Cue::Die.seconds() + 0.5);
    assert_eq!(rig.mixer.music_track(), Some(Cue::Level));
}

// --- Effects ------------------------------------------------------------------

#[test]
fn every_event_that_should_sound_adds_a_voice() {
    let events = [
        GameEvent::Jumped,
        GameEvent::Rebounded { x: 20.0, y: 5.0 },
        GameEvent::Bounced { x: 20.0, y: 5.0 },
        GameEvent::Sprung { x: 20.0, y: 5.0 },
        GameEvent::NemesisMet,
        GameEvent::DashStarted {
            x: 20.0,
            y: 5.0,
            facing_right: true,
        },
        GameEvent::Landed {
            speed: LAND_HEAVY_SPEED,
        },
        GameEvent::CoinCollected { x: 10.0, y: 5.0 },
        GameEvent::EnemyStomped { x: 30.0, y: 5.0 },
        GameEvent::CatSent { x: 20.0, y: 5.0 },
        GameEvent::CatStruck { x: 30.0, y: 5.0 },
        GameEvent::PlayerHurt,
        GameEvent::PlayerDied,
        GameEvent::CheckpointReached { x: 50.0, y: 0.0 },
        GameEvent::LevelComplete,
        GameEvent::GameOver,
    ];
    for event in events {
        let mut rig = Rig::new(AudioSettings::default());
        rig.screen(Screen::Playing);
        let before = rig.mixer.voice_count();
        let commands = rig.event(event);
        assert_eq!(
            rig.mixer.voice_count(),
            before + 1,
            "{event:?}: {commands:?}"
        );
        assert!(rig.render(0.05) > 0.005, "{event:?} is heard");
    }
}

#[test]
fn the_end_of_a_dash_is_silent() {
    let mut director = Director::new(AudioSettings::default());
    assert!(director
        .event(&GameEvent::DashEnded { x: 20.0, y: 5.0 })
        .is_empty());
}

#[test]
fn a_soft_landing_is_silent_and_a_hard_one_is_louder_and_lower() {
    let mut director = Director::new(AudioSettings::default());
    for speed in [0.0, LAND_MIN_SPEED - 1.0, f32::NAN, -500.0] {
        assert!(director.event(&GameEvent::Landed { speed }).is_empty());
    }
    let land = |director: &mut Director, speed: f32| match director
        .event(&GameEvent::Landed { speed })[..]
    {
        [Command::Play {
            sound: Cue::Land,
            gain,
            pitch,
            ..
        }] => (gain, pitch),
        ref other => panic!("{other:?}"),
    };
    let (soft_gain, soft_pitch) = land(&mut director, LAND_MIN_SPEED);
    let (hard_gain, hard_pitch) = land(&mut director, LAND_HEAVY_SPEED);
    let (max_gain, _) = land(&mut director, 10.0 * LAND_HEAVY_SPEED);
    assert!(hard_gain > soft_gain && hard_pitch < soft_pitch);
    assert_eq!(max_gain, hard_gain, "capped");
}

#[test]
fn a_stomp_combo_climbs_and_landing_resets_it() {
    let mut director = Director::new(AudioSettings::default());
    let stomp = |director: &mut Director| match director
        .event(&GameEvent::EnemyStomped { x: 0.0, y: 0.0 })[..]
    {
        [Command::Play { pitch, .. }] => pitch,
        ref other => panic!("{other:?}"),
    };
    let first = stomp(&mut director);
    let second = stomp(&mut director);
    assert_eq!(first, 1.0);
    assert!(
        (second / first - 2f32.powf(2.0 / 12.0)).abs() < 1e-4,
        "a whole tone up"
    );
    for _ in 0..10 {
        stomp(&mut director);
    }
    assert!(
        stomp(&mut director) <= 2f32.powf(10.0 / 12.0) + 1e-4,
        "capped"
    );
    director.event(&GameEvent::Landed { speed: 0.0 });
    assert_eq!(stomp(&mut director), 1.0, "back on the ground");

    // Each of two players climbs on their own.
    for acts in [true, false] {
        director.event(&GameEvent::SecondPlayer(acts));
        if acts {
            assert_eq!(stomp(&mut director), 1.0);
            director.event(&GameEvent::Landed { speed: 0.0 });
        }
    }
    assert!(stomp(&mut director) > 1.0);
}

#[test]
fn each_player_has_the_instrument_of_their_hero() {
    let mut director = Director::new(AudioSettings::default());
    let sound = |d: &mut Director| d.notes(&GameEvent::Jumped)[0].sound;
    let first = sound(&mut director);
    director.event(&GameEvent::SecondPlayer(true));
    assert_ne!(sound(&mut director), first);
    director.event(&GameEvent::SecondPlayer(false));
    assert_eq!(sound(&mut director), first);
}

#[test]
fn positioned_sounds_pan_with_the_view_and_others_stay_centred() {
    let mut director = Director::new(AudioSettings::default());
    let pan_of = |commands: Commands| match commands[..] {
        [Command::Play { pan, .. }] => pan,
        ref other => panic!("{other:?}"),
    };
    let coin = |x| GameEvent::CoinCollected { x, y: 0.0 };
    assert_eq!(pan_of(director.event(&coin(900.0))), 0.0, "no view yet");
    director.set_view(500.0, 400.0);
    assert!(pan_of(director.event(&coin(300.0))) < 0.0);
    assert!(pan_of(director.event(&coin(700.0))) > 0.0);
    assert_eq!(pan_of(director.event(&coin(500.0))), 0.0);
    let far = pan_of(director.event(&coin(1e6)));
    assert!((far - director::PAN_WIDTH).abs() < 1e-6, "clamped: {far}");
    assert_eq!(pan_of(director.event(&GameEvent::Jumped)), 0.0);
}

#[test]
fn the_same_game_always_sounds_the_same() {
    let script = [
        GameEvent::Jumped,
        GameEvent::Jumped,
        GameEvent::Landed { speed: 400.0 },
        GameEvent::EnemyStomped { x: 1.0, y: 2.0 },
        GameEvent::Jumped,
        GameEvent::CoinCollected { x: 3.0, y: 4.0 },
        GameEvent::Jumped,
        GameEvent::Jumped,
    ];
    let run = || {
        let mut director = Director::new(AudioSettings::default());
        let mut all = director.screen(Screen::Playing);
        for event in &script {
            all.extend(director.event(event));
        }
        all
    };
    assert_eq!(run(), run());
    // Jumps vary, slightly: within half a semitone of the rendered pitch.
    let pitches: Vec<f32> = run()
        .iter()
        .filter_map(|c| match c {
            Command::Play {
                sound: Cue::Jump,
                pitch,
                ..
            } => Some(*pitch),
            _ => None,
        })
        .collect();
    assert_eq!(pitches.len(), 5);
    assert!(pitches.windows(2).any(|w| w[0] != w[1]));
    assert!(pitches.iter().all(|p| (p.log2() * 12.0).abs() < 0.5));
}

// --- Volume and mute ----------------------------------------------------------

#[test]
fn mute_silences_everything_and_unmute_brings_it_back() {
    let mut rig = Rig::new(AudioSettings::default());
    rig.screen(Screen::Title);
    rig.render(2.0);
    let open = rig.render(1.0);
    assert!(open > 0.01, "audible: {open}");

    assert_eq!(rig.toggle_mute(), [Command::Volume(0.0)]);
    assert!(rig.director.settings().muted);
    rig.event(GameEvent::CoinCollected { x: 0.0, y: 0.0 });
    rig.render(1.0);
    let muted = rig.render(0.5);
    assert!(muted < open * 0.01, "muted {muted} vs {open}");
    // The volume can change while muted; it is heard on unmute.
    assert!(rig.set_volume(0.5).is_empty());

    assert_eq!(rig.toggle_mute(), [Command::Volume(0.5)]);
    rig.render(1.0);
    let back = rig.render(1.0);
    assert!(back > open * 0.25, "unmuted {back} vs {open}");
}

#[test]
fn the_volume_is_clamped_and_only_sent_when_it_changes() {
    let mut director = Director::new(AudioSettings::default());
    assert_eq!(director.start(), [Command::Volume(0.8)]);
    assert_eq!(director.set_volume(5.0), [Command::Volume(1.0)]);
    assert_eq!(director.settings().volume, 1.0);
    assert!(director.set_volume(1.0).is_empty(), "unchanged");
    assert_eq!(director.set_volume(-3.0), [Command::Volume(0.0)]);
    assert!(director.set_volume(f32::NAN).is_empty());
    assert_eq!(director.settings().volume, 0.0);
    assert!(director.set_muted(false).is_empty(), "already unmuted");

    let muted = Director::new(AudioSettings {
        volume: 7.0,
        muted: true,
    });
    assert_eq!(muted.settings().volume, 1.0);
    assert_eq!(muted.start(), [Command::Volume(0.0)], "starts muted");
    let nan = Director::new(AudioSettings {
        volume: f32::NAN,
        muted: false,
    });
    assert_eq!(nan.settings().volume, AudioSettings::default().volume);
}

#[test]
fn volume_zero_is_silence_on_the_mixer() {
    let mut rig = Rig::new(AudioSettings {
        volume: 0.0,
        muted: false,
    });
    // A fresh Sonomorph mixer starts at volume 1 and eases to the one asked
    // for (docs/audio.md, limitations), exponentially: let it get there.
    rig.render(3.0);
    rig.screen(Screen::Playing);
    rig.event(GameEvent::Jumped);
    assert!(rig.render(1.0) < 1e-5);
}

// --- Audio ----------------------------------------------------------------------

#[test]
fn audio_without_a_device_is_honestly_silent_and_takes_every_call() {
    let mut audio = Audio::silent(AudioSettings::default());
    assert!(audio.is_silent());
    audio.on_screen(Screen::Title);
    audio.on_screen(Screen::Title);
    audio.on_screen(Screen::Playing);
    audio.set_view(0.0, 640.0);
    for event in [
        GameEvent::Jumped,
        GameEvent::Landed { speed: 600.0 },
        GameEvent::PlayerHurt,
        GameEvent::LevelComplete,
    ] {
        audio.on_event(&event);
    }
    audio.set_volume(2.0);
    assert_eq!(audio.volume(), 1.0);
    audio.toggle_mute();
    assert!(audio.is_muted());
    audio.set_muted(false);
    assert!(!audio.is_muted());
    assert_eq!(audio.settings().volume, 1.0);
    assert!(format!("{audio:?}").contains("silent: true"));
}

#[test]
fn audio_new_never_panics_and_reports_what_it_opened() {
    // Muted, so a machine that does have a device hears nothing.
    let mut audio = Audio::new(AudioSettings {
        volume: 0.5,
        muted: true,
    });
    #[cfg(not(feature = "audio"))]
    assert!(audio.is_silent(), "no feature, no device");
    #[cfg(feature = "audio")]
    assert_eq!(audio.is_silent(), audio.output.is_none());
    audio.on_screen(Screen::Title);
    audio.on_event(&GameEvent::Jumped);
    assert!(audio.is_muted());
    assert_eq!(audio.volume(), 0.5);
}

#[test]
fn every_cue_the_director_can_emit_has_a_rendered_sample() {
    use std::collections::HashSet;

    let mut emitted = HashSet::new();
    let mut notes = HashSet::new();
    let mut collect = |commands: &Commands| {
        for command in commands {
            match command {
                Command::Play { sound, .. } => emitted.insert(*sound),
                Command::Music(Some(track)) => emitted.insert(*track),
                _ => false,
            };
        }
    };

    let director = Director::new(AudioSettings::default());
    collect(&director.start());
    for screen in [
        Screen::Title,
        Screen::Map,
        Screen::Playing,
        Screen::Paused,
        Screen::LevelComplete,
        Screen::GameOver,
    ] {
        collect(&Director::new(AudioSettings::default()).screen(screen));
    }
    for tune in [Tune::Cave, Tune::Glacier, Tune::Boss, Tune::Meadow] {
        let mut director = Director::new(AudioSettings::default());
        director.tune(tune);
        collect(&director.screen(Screen::Playing));
    }
    let events = [
        GameEvent::BossWoke { x: 30.0, y: 5.0 },
        GameEvent::NemesisMet,
        GameEvent::BossHit { x: 30.0, y: 5.0 },
        GameEvent::BossDefeated { x: 30.0, y: 5.0 },
        GameEvent::MapMoved,
        GameEvent::PathOpened,
        GameEvent::Jumped,
        GameEvent::DashStarted {
            x: 20.0,
            y: 5.0,
            facing_right: true,
        },
        GameEvent::Landed {
            speed: LAND_HEAVY_SPEED,
        },
        GameEvent::CoinCollected { x: 10.0, y: 5.0 },
        GameEvent::EnemyStomped { x: 30.0, y: 5.0 },
        GameEvent::CatSent { x: 20.0, y: 5.0 },
        GameEvent::CatStruck { x: 30.0, y: 5.0 },
        GameEvent::PlayerHurt,
        GameEvent::PlayerDied,
        GameEvent::CheckpointReached { x: 50.0, y: 0.0 },
        GameEvent::LevelComplete,
        GameEvent::GameOver,
    ];
    for event in events
        .iter()
        .chain(&[GameEvent::DashEnded { x: 20.0, y: 5.0 }])
    {
        let mut director = Director::new(AudioSettings::default());
        collect(&director.screen(Screen::Playing));
        collect(&director.event(event));
        for character in Character::ALL {
            let mood = Mood {
                character,
                ..Mood::default()
            };
            director.mood(&mood, false);
            notes.extend(director.notes(event).iter().map(|n| n.sound));
        }
    }
    emitted.extend(notes);

    for cue in Cue::ALL {
        assert!(
            emitted.contains(&cue),
            "{cue:?} is never emitted: dead sample"
        );
    }
    for cue in &emitted {
        assert!(
            Cue::ALL.contains(cue),
            "{cue:?} is emitted but not in Cue::ALL"
        );
        assert!(!cue.pcm().is_empty(), "{cue:?} has no rendered sample");
    }
}

#[test]
fn the_tune_follows_the_level_and_its_boss() {
    let music = |commands: &Commands| -> Vec<Option<Cue>> {
        let mut tracks = Vec::new();
        for command in commands {
            if let Command::Music(track) = command {
                tracks.push(*track);
            }
        }
        tracks
    };
    let mut director = Director::new(AudioSettings::default());
    director.screen(Screen::Map);
    assert_eq!(director.music(), Some(Cue::Map));
    // Asked for on the map, it waits for the level.
    assert!(director.tune(Tune::Cave).is_empty());
    director.screen(Screen::Playing);
    assert_eq!(director.music(), Some(Cue::Caverns));
    assert_eq!(music(&director.tune(Tune::Boss)), [Some(Cue::Boss)]);
    assert!(director.tune(Tune::Boss).is_empty(), "safe every frame");
    // Pausing keeps it; beating the boss brings the level's back.
    assert!(music(&director.screen(Screen::Paused)).is_empty());
    assert_eq!(director.music(), Some(Cue::Boss));
    director.screen(Screen::Playing);
    assert_eq!(music(&director.tune(Tune::Cave)), [Some(Cue::Caverns)]);
}

// --- The music follows the game -------------------------------------------------

/// A mood in the middle of a level: on the move, nothing wrong.
fn running() -> Mood {
    Mood {
        pace: 1.0,
        rest: 0.0,
        ..Mood::default()
    }
}

fn playing() -> Director {
    let mut director = Director::new(AudioSettings::default());
    director.screen(Screen::Playing);
    director
}

fn blend(mood: Mood) -> Blend {
    playing().mood(&mood, false).expect("the first is news")
}

fn level(blend: &Blend, layer: Layer) -> f32 {
    blend.layers[layer as usize]
}

#[test]
fn the_drums_come_with_the_pace_and_the_tune_with_them() {
    let (still, run) = (blend(Mood::default()), blend(running()));
    assert_eq!(level(&still, Layer::Base), 1.0, "the bass never stops");
    assert_eq!(level(&still, Layer::Groove), 0.0);
    assert!(level(&still, Layer::Lead) < 0.5);
    assert_eq!(run.layers, [1.0, 1.0, 1.0, 0.0, 0.0], "the loop as written");
    // A fight drums on even if the hero stands.
    let mut director = playing();
    director.tune(Tune::Boss);
    let fight = director.mood(&Mood::default(), false).expect("news");
    assert!(level(&fight, Layer::Groove) > 0.5);
}

#[test]
fn each_feeling_has_its_sound() {
    let with = |change: fn(&mut Mood)| {
        let mut mood = running();
        change(&mut mood);
        blend(mood)
    };
    assert!(level(&with(|m| m.flow = 1.0), Layer::Spark) > 0.9);
    assert!(level(&with(|m| m.danger = 1.0), Layer::Danger) > 0.8);
    assert_eq!(with(|m| m.air = 0.2).lift, 0.0, "a hop keeps its bass");
    assert_eq!(with(|m| m.air = 1.0).lift, 1.0);
    let (hit, frail) = (with(|m| m.stun = 1.0).open, with(|m| m.frail = 1.0).open);
    assert!(hit < frail && frail < 1.0, "{hit} {frail}");
    assert!(with(|m| m.dead = true).rate < 0.7);
    let hurry = playing().mood(&running(), true).expect("news");
    assert!(hurry.rate > 1.0);
}

#[test]
fn a_steady_mood_sends_nothing_more_and_other_screens_play_it_straight() {
    let mut director = playing();
    assert!(director.mood(&running(), false).is_some());
    for _ in 0..100 {
        assert!(director.mood(&running(), false).is_none());
    }
    director.screen(Screen::Paused);
    let paused = director.mood(&running(), false).expect("muffled");
    assert!(paused.open < 0.5 && paused.layers == blend(running()).layers);
    assert!(director.mood(&running(), false).is_none());
    director.screen(Screen::Title);
    let title = director.mood(&Mood::default(), false);
    assert_eq!(title, Some(Blend::PLAIN));
}

#[test]
fn a_streak_climbs_the_chord_and_a_pause_or_a_hit_starts_it_over() {
    let mut director = playing();
    director.mood(&running(), false);
    let coin = GameEvent::CoinCollected { x: 0.0, y: 0.0 };
    let rung = |d: &mut Director| d.notes(&coin)[0].rung;
    assert_eq!([rung(&mut director), rung(&mut director)], [0, 1]);
    assert_eq!(director.notes(&GameEvent::Jumped)[0].rung, 2);
    assert_eq!(rung(&mut director), 2, "a jump does not climb");
    assert!(director.notes(&GameEvent::PlayerHurt).is_empty());
    assert_eq!(rung(&mut director), 0);
    let mut later = running();
    later.rest = director::STREAK_SECS + 0.1;
    director.mood(&later, false);
    assert_eq!(rung(&mut director), 0);
}

#[test]
fn a_chain_of_moves_climbs_in_rhythm() {
    let mut director = Director::new(AudioSettings::default());
    let chain = [
        GameEvent::Sprung { x: 0.0, y: 0.0 },
        GameEvent::Rebounded { x: 0.0, y: 0.0 },
        GameEvent::Bounced { x: 0.0, y: 0.0 },
        GameEvent::Launched { x: 0.0, y: 0.0 },
    ];
    for (i, event) in chain.iter().enumerate() {
        let notes = director.notes(event);
        let places: Vec<_> = notes.iter().map(|n| (n.rung, n.wait)).collect();
        let rung = i as u32;
        assert_eq!(places, [(rung, 0), (rung + 2, 2)], "{event:?}");
    }
    // It stays at the top of the chord, and starts over with the streak.
    let start = |d: &mut Director| d.notes(&chain[0])[0].rung;
    assert_eq!([(); 3].map(|()| start(&mut director)), [4, 4, 4]);
    director.notes(&GameEvent::PlayerHurt);
    // What the streak has reached is another matter.
    for _ in 0..9 {
        director.notes(&GameEvent::CoinCollected { x: 0.0, y: 0.0 });
    }
    assert_eq!([(); 3].map(|()| start(&mut director)), [0, 1, 2]);
}

#[test]
fn zones_decided_together_sound_once() {
    let mut director = playing();
    let zone = GameEvent::ZoneObserved { x: 0.0, y: 0.0 };
    let sounds = |d: &mut Director| (d.event(&zone).len(), d.notes(&zone).len());
    assert_eq!([(); 2].map(|()| sounds(&mut director)), [(1, 3), (0, 0)]);
    director.mood(&running(), false);
    assert_eq!(sounds(&mut director), (1, 3), "the next frame");
}

/// However far into a sixteenth the player moves, the notes of a rhythm keep their distance.
#[test]
fn notes_asked_for_together_stay_as_far_apart() {
    for late in [0.0, 0.02, 0.05, 0.08] {
        let mut band = Band::new(mixer_config(), RATE, Clock::default());
        band.apply(Order::Mix(Command::Music(Some(Cue::Level))));
        // A sixteenth at 150 BPM is 0.1 s.
        hear(&mut band, 2.005 + late);
        for wait in [0, 2] {
            band.apply(Order::Note(Note {
                sound: Cue::Pluck,
                rung: 0,
                wait,
                gain: 0.3,
                pan: 0.0,
            }));
        }
        // Voices end too: what counts is when there is one more.
        let mut heard = Vec::new();
        let mut before = 0;
        for step in 0..50 {
            let now = band.voice_count();
            if now > before {
                heard.push(step);
            }
            before = now;
            hear(&mut band, 0.01);
        }
        assert_eq!(heard.len(), 2, "{late}: {heard:?}");
        // The first may start up to a third of a sixteenth late, the second never does.
        assert!(
            (16..=21).contains(&(heard[1] - heard[0])),
            "{late}: {heard:?}"
        );
    }
}

#[test]
fn a_doubt_insists_until_the_chord_resolves() {
    let mut director = Director::new(AudioSettings::default());
    director.screen(Screen::Playing);
    let danger = |director: &mut Director, doubt, danger| {
        let mood = Mood {
            doubt,
            danger,
            ..Mood::default()
        };
        director.mood(&mood, false).unwrap().layers[Layer::Danger as usize]
    };
    let calm = danger(&mut director, 0.0, 0.0);
    let doubt = danger(&mut director, 1.0, 0.0);
    let monster = danger(&mut director, 1.0, 1.0);
    assert!(calm == 0.0 && calm < doubt && doubt < monster);

    let notes = director.notes(&GameEvent::ZoneObserved { x: 0.0, y: 0.0 });
    let rungs: Vec<u32> = notes.iter().map(|n| n.rung).collect();
    assert_eq!(rungs, [2, 1, 0], "down to the root");
    assert_eq!(director.notes(&GameEvent::Jumped)[0].rung, 0, "no deed");
}

#[test]
fn notes_belong_to_the_chord_of_the_moment() {
    let level = Cue::Level.score().expect("a loop");
    let pitch = |semitones: i32| 2f32.powf(semitones as f32 / 12.0);
    // Bar 1 is G (D, G, B from the lowest up), bar 2 is C.
    assert_eq!(level.note(0.0, 0), pitch(2));
    assert_eq!(level.note(0.0, 1), pitch(7));
    assert_eq!(level.note(0.0, 3), pitch(14), "then the octave");
    assert_eq!(level.note(4.0, 0), pitch(0));
    for cue in LOOPS {
        let score = cue.score().expect("a loop");
        for rung in 0..40 {
            let p = score.note(rung as f32 * 1.7, rung);
            assert!((1.0..=4.0 * pitch(11)).contains(&p), "{cue:?} {rung}: {p}");
        }
    }
}

/// A band in the middle of the meadow's loop, its opening fade done.
fn band(cue: Cue) -> Band {
    let mut band = Band::new(mixer_config(), RATE, Clock::default());
    band.apply(Order::Mix(Command::Music(Some(cue))));
    hear(&mut band, 1.6);
    band
}

/// `secs` of `band`, both sides added.
fn hear(band: &mut Band, secs: f32) -> Vec<f32> {
    let mut out = vec![0.0; 2 * (secs * RATE as f32) as usize];
    for buffer in out.chunks_mut(2 * 441) {
        band.render(buffer, 2);
    }
    out.chunks(2).map(|f| f[0] + f[1]).collect()
}

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt()
}

#[test]
fn a_layer_is_heard_when_asked_for_and_only_then() {
    let mut quiet = band(Cue::Level);
    let mut full = band(Cue::Level);
    let (mut less, mut more) = (Blend::PLAIN, Blend::PLAIN);
    less.layers = [1.0, 0.0, 0.0, 0.0, 0.0];
    more.layers = [1.0; 5];
    quiet.apply(Order::Blend(less));
    full.apply(Order::Blend(more));
    hear(&mut quiet, 4.0);
    hear(&mut full, 4.0);
    let (a, b) = (rms(&hear(&mut quiet, 3.0)), rms(&hear(&mut full, 3.0)));
    assert!(a > 0.02 && b > 1.2 * a, "{a} {b}");
}

#[test]
fn changes_never_click() {
    let mut band = band(Cue::Boss);
    let steepest = |s: &[f32]| {
        s.windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0f32, f32::max)
    };
    let plain = steepest(&hear(&mut band, 6.0));
    for i in 0..40 {
        let on = (i % 2) as f32;
        band.apply(Order::Blend(Blend {
            layers: [1.0, on, 1.0 - on, 0.0, 0.0],
            open: on,
            lift: 1.0 - on,
            rate: 1.0,
        }));
        let s = steepest(&hear(&mut band, 0.15));
        assert!(s <= plain * 1.5, "change {i}: {s} vs {plain}");
    }
}

#[test]
fn a_hit_muffles_the_music() {
    let treble = |s: &[f32]| rms(&s.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>());
    let (mut clear, mut muffled) = (band(Cue::Level), band(Cue::Level));
    muffled.apply(Order::Blend(Blend {
        open: 0.1,
        ..Blend::PLAIN
    }));
    hear(&mut clear, 1.0);
    hear(&mut muffled, 1.0);
    let (a, b) = (hear(&mut clear, 3.0), hear(&mut muffled, 3.0));
    assert!(treble(&b) < 0.3 * treble(&a));
    assert!(rms(&b) > 0.2 * rms(&a), "the bass is still there");
}

#[test]
fn the_tape_slows_down_and_the_clock_with_it() {
    let clock = Clock::default();
    assert_eq!(clock.beat(), None, "no music yet");
    let mut band = Band::new(mixer_config(), RATE, clock.clone());
    band.apply(Order::Mix(Command::Music(Some(Cue::Level))));
    hear(&mut band, 2.0);
    let beat = clock.beat().expect("playing");
    assert!((beat - 5.0).abs() < 0.05, "2 s at 150 BPM: {beat}");
    band.apply(Order::Blend(Blend {
        rate: 0.5,
        ..Blend::PLAIN
    }));
    hear(&mut band, 2.0);
    let before = clock.beat().expect("playing");
    hear(&mut band, 2.0);
    let beats = clock.beat().expect("playing") - before;
    assert!((beats - 2.5).abs() < 0.05, "half speed: {beats}");
}

#[test]
fn notes_wait_for_the_sixteenth_and_the_mixer_plays_them() {
    let note = |wait| {
        Order::Note(Note {
            sound: Cue::Pluck,
            rung: 0,
            wait,
            gain: 0.3,
            pan: 0.0,
        })
    };
    // A sixteenth at 150 BPM is 0.1 s. Stop half-way through one.
    let mut band = Band::new(mixer_config(), RATE, Clock::default());
    band.apply(Order::Mix(Command::Music(Some(Cue::Level))));
    hear(&mut band, 2.05);
    band.apply(note(0));
    assert_eq!(band.voice_count(), 0, "not in the middle of one");
    hear(&mut band, 0.07);
    assert_eq!(band.voice_count(), 1);
    // Just after the sixteenth it is played at once.
    band.apply(note(0));
    assert_eq!(band.voice_count(), 2);
    // And one that waits counts from that same sixteenth.
    band.apply(note(1));
    hear(&mut band, 0.05);
    assert_eq!(band.voice_count(), 2, "not yet");
    hear(&mut band, 0.05);
    assert_eq!(band.voice_count(), 3);
    for _ in 0..200 {
        band.apply(note(40));
    }
    hear(&mut band, 0.1);
    // With no music there is no beat to wait for.
    let mut silent = Band::new(mixer_config(), RATE, Clock::default());
    silent.apply(note(0));
    assert_eq!(silent.voice_count(), 1);
}

#[test]
fn everything_at_once_stays_inside_full_scale() {
    let mut band = band(Cue::Boss);
    band.apply(Order::Blend(Blend {
        layers: [1.0; 5],
        ..Blend::PLAIN
    }));
    for cue in EFFECTS {
        band.apply(Order::Mix(Command::Play {
            sound: cue,
            gain: 1.0,
            pan: 0.0,
            pitch: 1.0,
            duck: 0.0,
        }));
    }
    let mut out = vec![0.0; 2 * RATE as usize];
    band.render(&mut out, 2);
    assert!(out.iter().all(|s| s.abs() <= 1.0));
    // And any layout of channels is filled.
    for channels in [1, 6] {
        let mut out = vec![9.0; channels * 1000];
        band.render(&mut out, channels);
        assert!(out.iter().all(|s| s.abs() <= 1.0), "{channels} channels");
    }
}

#[test]
fn without_a_device_the_beat_runs_at_the_tempo() {
    let mut audio = Audio::silent(AudioSettings::default());
    audio.on_screen(Screen::Playing);
    let start = audio.beat(0.0);
    for _ in 0..60 {
        audio.beat(1.0 / 60.0);
    }
    let beats = audio.beat(0.0) - start;
    assert!((beats - 2.5).abs() < 0.01, "150 BPM: {beats}");
    audio.on_mood(&running(), false);
}
