//! The contract between the simulation and what reacts to it.
//!
//! [`crate::game::Game`] pushes a [`GameEvent`] at the moment something
//! happens, once. The frontend drains them every frame and hands each to the
//! audio layer and to the visual feedback. Nothing that consumes an event can
//! change the simulation: sound and drawing only read the game.
//!
//! Changes here are a contract change for three owners (simulation, audio,
//! frontend): add variants, do not repurpose them.

/// Something that happened during one simulation step.
///
/// Positions are world coordinates in pixels (y grows downwards), so the
/// frontend can spawn particles or floating score text where it happened.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameEvent {
    /// The player left the ground under their own power (not by walking off).
    Jumped,
    /// The player touched down after being airborne. `speed` is the downward
    /// speed at impact in px/s, so a long fall can sound and look heavier.
    Landed { speed: f32 },
    /// Lola jumped off a wall. (`x`, `y`) is where she touched it.
    Rebounded { x: f32, y: f32 },
    /// Nico turned a heavy landing into a high jump. (`x`, `y`) is his feet.
    Bounced { x: f32, y: f32 },
    /// Nico started to slam down. (`x`, `y`) is his centre. [`GameEvent::Landed`]
    /// follows when a floor stops him.
    SlamStarted { x: f32, y: f32 },
    /// A slam broke the cracked block centred on (`x`, `y`).
    BlockBroken { x: f32, y: f32 },
    /// A gate opened or closed around (`x`, `y`), its middle.
    GateMoved { x: f32, y: f32, open: bool },
    /// A zone that could have been several things is one of them now.
    ZoneObserved { x: f32, y: f32 },
    /// Nico's slam fixed a zone for good.
    ZoneAnchored { x: f32, y: f32 },
    /// A bet was paid for and drawn: `coins` is how many more, or fewer, the party has.
    BetPlayed {
        x: f32,
        y: f32,
        won: bool,
        coins: u32,
    },
    /// A hero jumped into a bet without the coins for it.
    BetRefused { x: f32, y: f32 },
    /// A shake was paid for; a `ZoneObserved` follows for each zone drawn again.
    Shaken,
    /// A shake was refused, and nothing paid.
    ShakeRefused,
    /// The player took the other hero over, at (`x`, `y`), their centre.
    HeroSwitched { x: f32, y: f32 },
    /// A hero came back, at (`x`, `y`), their centre: the one nobody plays beside the
    /// other; of two players, whoever fell, or was left behind.
    HelperJoined { x: f32, y: f32 },
    /// The events from here on are the second player's (`true`), or the first one's
    /// again. Only where there are any: events are the first player's by default.
    SecondPlayer(bool),
    /// A spring threw the player up. (`x`, `y`) is where their feet were.
    Sprung { x: f32, y: f32 },
    /// Nico's slam threw Lola up. (`x`, `y`) is where her feet were.
    Launched { x: f32, y: f32 },
    /// A coin was picked up.
    CoinCollected { x: f32, y: f32 },
    /// The player defeated an enemy by landing on it.
    EnemyStomped { x: f32, y: f32 },
    /// The player was hit and lost a hit point but is still alive. Or, of two
    /// players, fell out of the level.
    PlayerHurt,
    /// The player lost a life (hit with no protection left, or fell into a pit).
    PlayerDied,
    /// A checkpoint was activated for the first time.
    CheckpointReached { x: f32, y: f32 },
    /// The goal was reached.
    LevelComplete,
    /// The last life was lost.
    GameOver,
    /// A dash began at (`x`, `y`), the player's centre.
    DashStarted { x: f32, y: f32, facing_right: bool },
    /// A dash ended, for any reason, at (`x`, `y`), the player's centre.
    DashEnded { x: f32, y: f32 },
    /// Lola's cat set off from (`x`, `y`), its centre, for an enemy or coins.
    CatSent { x: f32, y: f32 },
    /// The cat defeated an enemy whose top-centre is (`x`, `y`).
    CatStruck { x: f32, y: f32 },
    /// The cat vanished from, or reappeared at, (`x`, `y`), its centre.
    CatPuffed { x: f32, y: f32 },
    /// The cat was called but had nothing to go for. (`x`, `y`) is its centre.
    CatIdle { x: f32, y: f32 },
    /// The player stepped into the boss's arena. (`x`, `y`) is its centre.
    BossWoke { x: f32, y: f32 },
    /// The boss of this room is a nemesis: it knows you.
    NemesisMet,
    /// A stomp on the boss counted, and it has more hits left.
    BossHit { x: f32, y: f32 },
    /// The boss took its last hit: the goal is open.
    BossDefeated { x: f32, y: f32 },
    /// On the world map, the hero set off along a path.
    MapMoved,
    /// On the world map, a path opened after a level was cleared.
    PathOpened,
}

/// The screen the game is on. The audio layer picks the music from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Screen {
    /// The main menu.
    Title,
    /// Walking on a world's map, between levels.
    Map,
    /// In the level.
    Playing,
    /// In the level, paused.
    Paused,
    /// The victory screen after the goal.
    LevelComplete,
    /// The game-over screen after the last life.
    GameOver,
}
