//! Headless tests: the embedded cues as `build.rs` rendered them, and the
//! director's commands played by a real `sonomorph::chip8::Mixer` with no
//! device behind it.

use sonomorph::chip8::{mulaw, Command, Mixer, MixerConfig, Sound};

use super::director::{Commands, Director, LAND_HEAVY_SPEED, LAND_MIN_SPEED, PAUSED_MUSIC_LEVEL};
use super::*;
use crate::events::{GameEvent, Screen};

/// The rate the test mixer writes at: the cues' own, so a frame is a sample.
const RATE: u32 = SAMPLE_RATE;

/// The director and a mixer that hears everything it says.
struct Rig {
    director: Director,
    mixer: Mixer<Cue>,
}

impl Rig {
    fn new(settings: AudioSettings) -> Self {
        let director = Director::new(settings);
        let mut mixer = Mixer::with_config(mixer_config(), RATE);
        for command in director.start() {
            mixer.apply(command);
        }
        Self { director, mixer }
    }

    fn apply(&mut self, commands: Commands) -> Commands {
        for &command in &commands {
            self.mixer.apply(command);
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

const EFFECTS: [Cue; 12] = [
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
        assert!(peak > 0.25, "{cue:?} peaks at {peak}");
        assert!(rms > 0.02, "{cue:?} has an RMS of {rms}");
        assert!(peak < 0.99, "{cue:?} reaches full scale: {peak}");
    }
}

#[test]
fn effects_are_short_and_each_within_its_budget() {
    let budget = |cue: Cue| match cue {
        Cue::Jump => 0.2,
        Cue::Dash => 0.25,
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
        assert_eq!(cue.pcm().len(), samples, "{cue:?}");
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
    for cue in LOOPS {
        let s = decoded(cue);
        let mut steps: Vec<f32> = s.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
        steps.sort_by(f32::total_cmp);
        let typical = steps[steps.len() * 999 / 1000];
        let seam = (s[0] - s[s.len() - 1]).abs();
        assert!(seam <= 2.0 * typical, "{cue:?}: seam {seam} vs {typical}");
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
    }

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
