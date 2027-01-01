//! The cue bank: every sound the game can make, as `build.rs` rendered it
//! with Sonomorph's chip8 engine from `audio/music/*.abc` and
//! `audio/sfx/*.abc`. The bytes are embedded in the binary and Sonomorph's
//! mixer reads them in place: a sound costs no memory beyond the binary.

use sonomorph::chip8::Sound;

/// The rate `build.rs` renders every score at (its `SAMPLE_RATE`), and so
/// the rate the mixer must read them at (`MixerConfig::sample_rate`).
pub const SAMPLE_RATE: u32 = 22_050;

/// What a cue is for, which decides how it is played.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CueKind {
    /// A loop for [`sonomorph::chip8::Command::Music`]: never trimmed.
    Music,
    /// A short phrase that ends a level or a run, and holds the music.
    Stinger,
    /// A one-shot effect answering something the player did.
    Effect,
}

/// One sound, named the way the game names it. Each variant is one score
/// and one embedded `OUT_DIR/<name>.ulaw` (see [`Cue::name`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cue {
    /// `audio/music/title.abc`: the menu theme, looped.
    Title,
    /// `audio/music/level.abc`: the gameplay theme, looped.
    Level,
    /// `audio/music/map.abc`: walking between levels, looped.
    Map,
    /// `audio/music/caverns.abc`: the second world, looped.
    Caverns,
    /// `audio/music/glacier.abc`: the third world, looped.
    Glacier,
    /// `audio/music/boss.abc`: while a boss is awake, looped.
    Boss,
    /// `audio/music/level_clear.abc`: victory stinger.
    LevelClear,
    /// `audio/music/game_over.abc`: the last life lost.
    GameOver,
    /// `audio/sfx/jump.abc`: a rising blip.
    Jump,
    /// `audio/sfx/land.abc`: a soft low thud.
    Land,
    /// `audio/sfx/coin.abc`: a bright two-note chime.
    Coin,
    /// `audio/sfx/stomp.abc`: squash, then pop.
    Stomp,
    /// `audio/sfx/hurt.abc`: harsh, descending.
    Hurt,
    /// `audio/sfx/die.abc`: a short falling phrase.
    Die,
    /// `audio/sfx/checkpoint.abc`: an ascending flourish.
    Checkpoint,
    /// `audio/sfx/dash.abc`: a short whoosh.
    Dash,
    /// `audio/sfx/meow.abc`: Lola's cat sets off.
    Meow,
    /// `audio/sfx/swipe.abc`: the cat's claws land.
    Swipe,
    /// `audio/sfx/boss_hit.abc`: a boss takes a stomp, or wakes.
    BossHit,
    /// `audio/sfx/boss_down.abc`: a boss is beaten.
    BossDown,
}

impl Cue {
    /// Every cue, music first.
    pub const ALL: [Cue; 20] = [
        Cue::Title,
        Cue::Level,
        Cue::Map,
        Cue::Caverns,
        Cue::Glacier,
        Cue::Boss,
        Cue::LevelClear,
        Cue::GameOver,
        Cue::Jump,
        Cue::Land,
        Cue::Coin,
        Cue::Stomp,
        Cue::Hurt,
        Cue::Die,
        Cue::Checkpoint,
        Cue::Dash,
        Cue::Meow,
        Cue::Swipe,
        Cue::BossHit,
        Cue::BossDown,
    ];

    /// The score's file stem, and the embedded file's.
    pub const fn name(self) -> &'static str {
        match self {
            Cue::Title => "title",
            Cue::Level => "level",
            Cue::Map => "map",
            Cue::Caverns => "caverns",
            Cue::Glacier => "glacier",
            Cue::Boss => "boss",
            Cue::LevelClear => "level_clear",
            Cue::GameOver => "game_over",
            Cue::Jump => "jump",
            Cue::Land => "land",
            Cue::Coin => "coin",
            Cue::Stomp => "stomp",
            Cue::Hurt => "hurt",
            Cue::Die => "die",
            Cue::Checkpoint => "checkpoint",
            Cue::Dash => "dash",
            Cue::Meow => "meow",
            Cue::Swipe => "swipe",
            Cue::BossHit => "boss_hit",
            Cue::BossDown => "boss_down",
        }
    }

    pub const fn kind(self) -> CueKind {
        match self {
            Cue::Title | Cue::Level | Cue::Map | Cue::Caverns | Cue::Glacier | Cue::Boss => {
                CueKind::Music
            }
            Cue::LevelClear | Cue::GameOver => CueKind::Stinger,
            _ => CueKind::Effect,
        }
    }

    /// The rendered length, in seconds (one pass, for a loop).
    pub fn seconds(self) -> f32 {
        self.pcm().len() as f32 / SAMPLE_RATE as f32
    }
}

impl Sound for Cue {
    fn pcm(self) -> &'static [u8] {
        match self {
            Cue::Title => include_bytes!(concat!(env!("OUT_DIR"), "/title.ulaw")),
            Cue::Level => include_bytes!(concat!(env!("OUT_DIR"), "/level.ulaw")),
            Cue::Map => include_bytes!(concat!(env!("OUT_DIR"), "/map.ulaw")),
            Cue::Caverns => include_bytes!(concat!(env!("OUT_DIR"), "/caverns.ulaw")),
            Cue::Glacier => include_bytes!(concat!(env!("OUT_DIR"), "/glacier.ulaw")),
            Cue::Boss => include_bytes!(concat!(env!("OUT_DIR"), "/boss.ulaw")),
            Cue::LevelClear => include_bytes!(concat!(env!("OUT_DIR"), "/level_clear.ulaw")),
            Cue::GameOver => include_bytes!(concat!(env!("OUT_DIR"), "/game_over.ulaw")),
            Cue::Jump => include_bytes!(concat!(env!("OUT_DIR"), "/jump.ulaw")),
            Cue::Land => include_bytes!(concat!(env!("OUT_DIR"), "/land.ulaw")),
            Cue::Coin => include_bytes!(concat!(env!("OUT_DIR"), "/coin.ulaw")),
            Cue::Stomp => include_bytes!(concat!(env!("OUT_DIR"), "/stomp.ulaw")),
            Cue::Hurt => include_bytes!(concat!(env!("OUT_DIR"), "/hurt.ulaw")),
            Cue::Die => include_bytes!(concat!(env!("OUT_DIR"), "/die.ulaw")),
            Cue::Checkpoint => include_bytes!(concat!(env!("OUT_DIR"), "/checkpoint.ulaw")),
            Cue::Dash => include_bytes!(concat!(env!("OUT_DIR"), "/dash.ulaw")),
            Cue::Meow => include_bytes!(concat!(env!("OUT_DIR"), "/meow.ulaw")),
            Cue::Swipe => include_bytes!(concat!(env!("OUT_DIR"), "/swipe.ulaw")),
            Cue::BossHit => include_bytes!(concat!(env!("OUT_DIR"), "/boss_hit.ulaw")),
            Cue::BossDown => include_bytes!(concat!(env!("OUT_DIR"), "/boss_down.ulaw")),
        }
    }

    /// The stingers hold the music: the next track starts when they have
    /// rung out, never under them. `Die` holds it too, so that when the
    /// last life goes the game-over stinger can fade it out with
    /// `Command::CutHeld` instead of playing over it; while the player
    /// is still in the level nothing asks for new music, so nothing waits.
    fn holds_music(self) -> bool {
        matches!(self, Cue::LevelClear | Cue::GameOver | Cue::Die)
    }

    /// Who keeps a voice when all 32 are sounding: the rare, meaningful
    /// sounds over the frequent ones. A landing thud is the first to go.
    fn priority(self) -> u8 {
        match self {
            Cue::LevelClear | Cue::GameOver | Cue::Die => 4,
            Cue::Hurt | Cue::Checkpoint | Cue::BossHit | Cue::BossDown => 3,
            Cue::Coin | Cue::Stomp | Cue::Swipe => 2,
            Cue::Jump | Cue::Dash | Cue::Meow => 1,
            Cue::Land
            | Cue::Title
            | Cue::Level
            | Cue::Map
            | Cue::Caverns
            | Cue::Glacier
            | Cue::Boss => 0,
        }
    }
}
