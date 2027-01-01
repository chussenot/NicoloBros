//! The game's pixel art, as text.
//!
//! Each picture is a list of rows; each character is one art pixel, named in
//! [`super::palette::PALETTE`] (`.` is transparent). One art pixel covers
//! [`ART_PX`] world pixels, so a 16 x 16 picture fills one 32 px tile.
//! [`super::sprites`] turns these into textures at startup.
//!
//! Characters face RIGHT; the renderer mirrors them for `Facing::Left`.
//! Every character picture is anchored at its bottom-centre, which is drawn at
//! the simulation's `feet()`.
//!
//! All of it is original, drawn for this game.

/// A picture: rows of palette characters, all the same width.
pub type Art = &'static [&'static str];

/// World pixels per art pixel.
pub const ART_PX: f32 = 2.0;

// ---------------------------------------------------------------------------
// The hero: Nico, in a teal hooded coat with a long orange scarf.
// ---------------------------------------------------------------------------

pub const HERO_IDLE_0: Art = &[
    "................",
    "....kkkkkk......",
    "..kkhhttttkk....",
    ".khhttttttttk...",
    ".khttttttttttk..",
    "kTttttkkkkkkk...",
    "kTTttkssssssk...",
    "kTTttksskskSk...",
    "kTTttksskskSk...",
    ".kTTtkscsssck...",
    "..kOoooooooook..",
    "kOokthttttTTk...",
    ".kOktttttttTsk..",
    "..kkpppppppPk...",
    "...kppk..kppk...",
    "...kbbbk.kbbbk..",
];

/// Breathing out: the head sinks one pixel.
pub const HERO_IDLE_1: Art = &[
    "................",
    "................",
    "....kkkkkk......",
    "..kkhhttttkk....",
    ".khhttttttttk...",
    ".khttttttttttk..",
    "kTttttkkkkkkk...",
    "kTTttkssssssk...",
    "kTTttksskskSk...",
    "kTTttksskskSk...",
    ".kTTtkscsssck...",
    "..kOoooooooook..",
    "kOoktttttttTsk..",
    "..kkpppppppPk...",
    "...kppk..kppk...",
    "...kbbbk.kbbbk..",
];

/// Walk cycle: contact, passing (body up), contact (other leg), passing.
pub const HERO_WALK_0: Art = &[
    "................",
    "....kkkkkk......",
    "..kkhhttttkk....",
    ".khhttttttttk...",
    ".khttttttttttk..",
    "kTttttkkkkkkk...",
    "kTTttkssssssk...",
    "kTTttksskskSk...",
    "kTTttksskskSk...",
    ".kTTtkscsssck...",
    "..kOoooooooook..",
    "kOokthttttTTk...",
    ".kOktttttttTsk..",
    "..kkpppppppPk...",
    "..kPPk...kppk...",
    ".kBBBk...kbbbk..",
];

pub const HERO_WALK_1: Art = &[
    "....kkkkkk......",
    "..kkhhttttkk....",
    ".khhttttttttk...",
    ".khttttttttttk..",
    "kTttttkkkkkkk...",
    "kTTttkssssssk...",
    "kTTttksskskSk...",
    "kTTttksskskSk...",
    ".kTTtkscsssck...",
    "..kOoooooooook..",
    "kOokthttttTTk...",
    ".kOktttttttTsk..",
    "..kkpppppppPk...",
    "....kPpppk......",
    ".....kppk.......",
    ".....kbbbk......",
];

pub const HERO_WALK_2: Art = &[
    "................",
    "....kkkkkk......",
    "..kkhhttttkk....",
    ".khhttttttttk...",
    ".khttttttttttk..",
    "kTttttkkkkkkk...",
    "kTTttkssssssk...",
    "kTTttksskskSk...",
    "kTTttksskskSk...",
    ".kTTtkscsssck...",
    "..kOoooooooook..",
    "kOokthttttTTk...",
    ".kOktttttttTsk..",
    "..kkpppppppPk...",
    "..kppk...kPPk...",
    ".kbbbk...kBBBk..",
];

pub const HERO_WALK_3: Art = &[
    "....kkkkkk......",
    "..kkhhttttkk....",
    ".khhttttttttk...",
    ".khttttttttttk..",
    "kTttttkkkkkkk...",
    "kTTttkssssssk...",
    "kTTttksskskSk...",
    "kTTttksskskSk...",
    ".kTTtkscsssck...",
    "..kOoooooooook..",
    "kOokthttttTTk...",
    ".kOktttttttTsk..",
    "..kkpppppppPk...",
    "....kpPPPk......",
    ".....kPPk.......",
    ".....kBBBk......",
];

/// Running: leaning in, scarf streaming flat behind, long strides.
pub const HERO_RUN_0: Art = &[
    "................",
    ".....kkkkkk.....",
    "...kkhhttttkk...",
    "..khhttttttttk..",
    "..khttttttttttk.",
    ".kTttttkkkkkkk..",
    ".kTTttkssssssk..",
    ".kTTttksskskSk..",
    "kkTTttksskskSk..",
    "ooOkTtkscsssck..",
    "OoooOoooooooook.",
    "kkk.kthtttTTsk..",
    "...kkttttttTk...",
    "..kpppppppPPk...",
    ".kPPk....kppk...",
    "kBBk.....kbbbk..",
];

pub const HERO_RUN_1: Art = &[
    ".....kkkkkk.....",
    "...kkhhttttkk...",
    "..khhttttttttk..",
    "..khttttttttttk.",
    ".kTttttkkkkkkk..",
    ".kTTttkssssssk..",
    ".kTTttksskskSk..",
    "kkTTttksskskSk..",
    "ooOkTtkscsssck..",
    "OoooOoooooooook.",
    "kkk.kthtttTTsk..",
    "...kkttttttTk...",
    "...kpppppppPk...",
    "....kppkPPk.....",
    "....kbbbkBBk....",
    "................",
];

pub const HERO_RUN_2: Art = &[
    "................",
    ".....kkkkkk.....",
    "...kkhhttttkk...",
    "..khhttttttttk..",
    "..khttttttttttk.",
    ".kTttttkkkkkkk..",
    ".kTTttkssssssk..",
    ".kTTttksskskSk..",
    "kkTTttksskskSk..",
    "ooOkTtkscsssck..",
    "OoooOoooooooook.",
    "kkk.kthtttTTsk..",
    "...kkttttttTk...",
    "..kpppppppPPk...",
    ".kppk....kPPk...",
    "kbbk.....kBBBk..",
];

/// Braking against the run: leaning back, front boot dug in.
pub const HERO_SKID: Art = &[
    "................",
    "...kkkkkk.......",
    ".kkhhttttkk.....",
    "khhttttttttk....",
    "khttttttttttk...",
    "Tttttkkkkkkk....",
    "TTttkssssssk....",
    "TTttksskskSk....",
    "TTttksskskSk....",
    "kTTkscsssck.....",
    ".kOooooooook....",
    "kOktthtttTTsk...",
    ".kktttttttTk....",
    "...kpppppppPk...",
    "....kppk..kppk..",
    "...kbbbk...kbbbk",
];

/// Rising: knees tucked, scarf hanging back.
pub const HERO_JUMP: Art = &[
    "....kkkkkk......",
    "..kkhhttttkk....",
    ".khhttttttttk...",
    ".khttttttttttk..",
    "kTttttkkkkkkk...",
    "kTTttkssssssk...",
    "kTTttksskskSk...",
    "kTTttksskskSk...",
    ".kTTtkscsssck...",
    "..kOoooooooook..",
    ".kOkthttttTTsk..",
    "kOoktttttttTk...",
    "kOkkpppppppPk...",
    ".k.kPPkkppppk...",
    "...kBBk.kbbbk...",
    "........kkkk....",
];

/// Falling: legs dangling, scarf lifting.
pub const HERO_FALL: Art = &[
    "kk..............",
    "kOk.kkkkkk......",
    ".kOkhhttttkk....",
    ".kOhttttttttk...",
    ".khttttttttttk..",
    "kTttttkkkkkkk...",
    "kTTttkssssssk...",
    "kTTttksskskSk...",
    "kTTttksskskSk...",
    ".kTTtkscsssck...",
    "..kOoooooooook..",
    "..kkthttttTTsk..",
    "...kttttttTTk...",
    "...kpppppppPk...",
    "...kppk.kppk....",
    "..kbbbk.kbbbk...",
];

/// Hit: eyes squeezed shut, thrown back.
pub const HERO_HURT: Art = &[
    "................",
    "......kkkkkk....",
    "....kkhhttttkk..",
    "...khhttttttttk.",
    "...khttttttttttk",
    "..kTttttkkkkkkk.",
    "..kTTttkssssssk.",
    "..kTTttkskssksk.",
    "..kTTttksskkssk.",
    "...kTTtkscskSck.",
    "....kOooooooook.",
    "..kOkthttttTTk..",
    ".kOoktttttttTk..",
    ".kk.kpppppppk...",
    "...kppk.kppk....",
    "..kbbbk.kbbbk...",
];

/// Out of hearts: facing us, dizzy, arms flung up. The scarf has come off:
/// it falls as debris.
pub const HERO_DEAD: Art = &[
    "................",
    ".kk..........kk.",
    "kssk.kkkkkk.kssk",
    "ksskkhhttttkkssk",
    ".kttkhttttTkttk.",
    ".kttkkkkkkkkttk.",
    "..ktkssssssktk..",
    "..ktkskssksktk..",
    "..ktkskssksktk..",
    "..ktkcskkscktk..",
    "..ktkksssskktk..",
    "...kTttttttTTk..",
    "...ktttthtttk...",
    "...kpppppppPk...",
    "...kppk..kppk...",
    "..kbbbk..kbbbk..",
];

// ---------------------------------------------------------------------------
// Walker: a plum-shelled beetle that plods along and turns at ledges.
// ---------------------------------------------------------------------------

pub const WALKER_0: Art = &[
    "................",
    ".....kkkkk....k.",
    "...kkvllvvkk.k..",
    "..kvlvvvvyvVkk..",
    ".kvlvyyvvvvvVkk.",
    ".kvvvyyvvvyvkKKk",
    "kvvvvvvvvvvkKKKk",
    "kvvyvvvvvvVkwwKk",
    "kVvvvvvvvVVkwkKk",
    ".kVVVVVVVVkkKKk.",
    "..kkkkkkkkkkkk..",
    "..kk.kk..kk.kk..",
    ".kk..kk.kk..kk..",
];

pub const WALKER_1: Art = &[
    "................",
    ".....kkkkk....k.",
    "...kkvllvvkk.k..",
    "..kvlvvvvyvVkk..",
    ".kvlvyyvvvvvVkk.",
    ".kvvvyyvvvyvkKKk",
    "kvvvvvvvvvvkKKKk",
    "kvvyvvvvvvVkwwKk",
    "kVvvvvvvvVVkwkKk",
    ".kVVVVVVVVkkKKk.",
    "..kkkkkkkkkkkk..",
    "..kk..kk.kk..kk.",
    "..kk..kk.kk..kk.",
];

/// Stomped flat.
pub const WALKER_FLAT: Art = &[
    "...kkkkkkkkkk...",
    ".kkvvyvvvvyvvkk.",
    "kvlvvvvvyvvvVkwk",
    "kVVVVVVVVVVVVkkk",
    ".kkkkkkkkkkkkkk.",
];

// ---------------------------------------------------------------------------
// Hopper: a red jelly on a spring. It crouches before it jumps.
// ---------------------------------------------------------------------------

pub const HOPPER_IDLE: Art = &[
    "................",
    ".....kkkkkk.....",
    "...kknnrrrrkk...",
    "..knnrrrrrrrRk..",
    ".knrrrkkkkrrrRk.",
    ".knrrkwwwwkrrRk.",
    "krrrkwwkkwkrrRRk",
    "krrrkwwkkwkrrRRk",
    "krrrrkwwwwkrRRRk",
    ".kRrrrkkkkrrRRk.",
    "..kRRrrrrrRRRk..",
    "...kkkkkkkkkk...",
    "......kWWk......",
    ".....kgggk......",
    "......kWWk......",
    "....kKKKKKk.....",
];

/// Telegraph: squashed down on a compressed spring.
pub const HOPPER_CROUCH: Art = &[
    "................",
    "....kkkkkkkk....",
    "..kknnrrrrrrkk..",
    ".knnrrkkkkkrrRk.",
    "knrrrkwwkkwkrRRk",
    "krrrrkwwkkwkrRRk",
    "kRrrrrkkkkkrRRRk",
    ".kRRrrrrrrrRRRk.",
    "..kkkkkkkkkkkk..",
    ".....kgggk......",
    "....kKKKKKk.....",
];

/// In the air: stretched, spring hanging out.
pub const HOPPER_AIR: Art = &[
    ".....kkkkkk.....",
    "....knnrrrrk....",
    "...knrrrrrrRk...",
    "..knrrkkkkrrRk..",
    "..knrkwwwwkrRk..",
    ".krrkwwkkwkrRRk.",
    ".krrkwwkkwkrRRk.",
    ".krrrkwwwwkrRRk.",
    ".kRrrrkkkkrRRRk.",
    "..kRRrrrrrRRRk..",
    "...kkkkkkkkkk...",
    "......kWWk......",
    ".....kgggk......",
    "......kWWk......",
    ".....kgggk......",
    "....kKKKKKk.....",
];

/// Stomped flat.
pub const HOPPER_FLAT: Art = &[
    "....kkkkkkkk....",
    "..kknrrrrrrrkk..",
    ".knrrkwkkwkrRRk.",
    "kRRRRRRRRRRRRRRk",
    ".kkkkkkkkkkkkkk.",
];

// ---------------------------------------------------------------------------
// Coins: a gold piece with a gem stamp. Frames 0-2 turn it edge-on; the
// renderer plays 0, 1, 2, 1 (mirrored) for a full spin.
// ---------------------------------------------------------------------------

pub const COIN_0: Art = &[
    "....zzzz....",
    "..zzyyyyzz..",
    ".zyyuuyyyYz.",
    ".zyuyyyyyYz.",
    "zyuyyYYyyyYz",
    "zyuyYuuYyyYz",
    "zyuyYuyYyyYz",
    "zyyyyYYyyyYz",
    ".zyyyyyyyYz.",
    ".zYyyyyyYYz.",
    "..zzYYYYzz..",
    "....zzzz....",
];

pub const COIN_1: Art = &[
    "....zzzz....",
    "...zyyyyz...",
    "..zyuyyyYz..",
    "..zuyyyyYz..",
    "..zuyYyyYz..",
    "..zuYuYyYz..",
    "..zuYyYyYz..",
    "..zuyYyyYz..",
    "..zyyyyyYz..",
    "..zYyyyYYz..",
    "...zYYYYz...",
    "....zzzz....",
];

pub const COIN_2: Art = &[
    ".....zz.....",
    "....zuYz....",
    "....zuYz....",
    "....zuYz....",
    "....zuYz....",
    "....zuYz....",
    "....zuYz....",
    "....zuYz....",
    "....zuYz....",
    "....zuYz....",
    "....zuYz....",
    ".....zz.....",
];

// ---------------------------------------------------------------------------
// Tiles, 16 x 16 art pixels = one 32 px cell.
// ---------------------------------------------------------------------------

/// Ground with open air above it: a grass cap over dirt.
pub const GROUND_TOP: Art = &[
    "fefffeefffeeffef",
    "eeeeeeeeeeeeeeee",
    "eeEeeeeeEeeeeeEe",
    "EEdEEeEEdEEeEEdE",
    "dDddEdDddddEdDdd",
    "ddddddddaddddddd",
    "daddDddddddDddad",
    "dddddddDdddddddd",
    "ddDdddddddadddDd",
    "ddddaddddddddddd",
    "dddddddDddddaddd",
    "dDddddddddDddddd",
    "ddddddadddddddDd",
    "ddaddddddDdddddd",
    "dddddDdddddaddDd",
    "DddddddddddddddD",
];

/// Ground under ground: dirt with pebbles and darker strata.
pub const GROUND_FILL_A: Art = &[
    "dddDdddddddddddd",
    "ddddddadddDddddd",
    "daddddddddddddad",
    "ddddDddddddaDddd",
    "ddddddddDddddddd",
    "dDdddaddddddDddd",
    "ddddddddddddddda",
    "dddddDddddddaddd",
    "dadddddddDdddddd",
    "ddddddddddddDddd",
    "ddaddDdddddddddd",
    "dddddddddaddddDd",
    "dddDddddddddddda",
    "ddddddaddddDdddd",
    "dDddddddddddddDd",
    "ddddddddDddddddd",
];

pub const GROUND_FILL_B: Art = &[
    "ddddddddddddDddd",
    "dddaddddDddddddd",
    "ddddddddddddddDd",
    "dDddddddddaddddd",
    "ddddxxddddddddDd",
    "dddxDDxdddDddddd",
    "dddDxxDddddddddd",
    "ddddDDdddddddadd",
    "ddddddddDddddddd",
    "dadddddddddddddd",
    "ddddddDdddddxxdd",
    "dddddddddddxDDxd",
    "ddDdddaddddDxxDd",
    "ddddddddddddDDdd",
    "dddddDdddddddddd",
    "ddddddddddadddDd",
];

/// A solid brick block, two courses.
pub const BRICK: Art = &[
    "3333333433333334",
    "3111112431111124",
    "3111112431131124",
    "3113112431111124",
    "3111112431111124",
    "3111112431111124",
    "2222222422222224",
    "4444444444444444",
    "3334333333343333",
    "1124311111243111",
    "1124311311243111",
    "1124311111243131",
    "1124311111243111",
    "1124311111243111",
    "2224222222242222",
    "4444444444444444",
];

/// A one-way plank: stand on it, jump up through it.
pub const ONE_WAY: Art = &[
    "kkkkkkkkkkkkkkkk",
    "5555555555555555",
    "5655555556555555",
    "6666666666666666",
    "7777777777777777",
    "kkkkkkkkkkkkkkkk",
    "..k76k....k76k..",
    "..k6k......k6k..",
    "...kk......kk...",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

/// Spikes on the bottom half of the cell.
pub const SPIKES: Art = &[
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...k.......k....",
    "..kwk.....kwk...",
    "..kw9k....kw9k..",
    ".kw89k...kw89k..",
    ".kw899k..kw899k.",
    "kw8899kkkw8899k.",
    "kKKKKKKKKKKKKKKk",
    "kkkkkkkkkkkkkkkk",
];

// ---------------------------------------------------------------------------
// Flags and the goal. The poles are drawn by code; these are the cloth.
// ---------------------------------------------------------------------------

/// A checkpoint pennant before it is reached: grey, at the foot of the pole.
pub const PENNANT_OFF: Art = &[
    "kkk.........",
    "kWgkkk......",
    "kWWWggkkk...",
    "kWWgWWWggkk.",
    "kWgggWWWWWgk",
    "kWWgWWWggkk.",
    "kWWWggkkk...",
    "kWgkkk......",
    "kkk.........",
];

/// A reached checkpoint: orange with a gold star, waving at the top.
pub const PENNANT_ON_0: Art = &[
    "kkk.........",
    "koOkkk......",
    "koooOOkkk...",
    "kooyoooOOkk.",
    "koyyyoooooOk",
    "kooyoooOOkk.",
    "koooOOkkk...",
    "koOkkk......",
    "kkk.........",
];

pub const PENNANT_ON_1: Art = &[
    "kkk.........",
    "koOkk.......",
    "koooOkkk....",
    "kooyooOOkkk.",
    "koyyyooooOOk",
    "kooyoooOOOk.",
    "koooOOkkk...",
    "koOkkk......",
    "kkk.........",
];

/// The gold orb on top of the goal pole.
pub const GOAL_ORB: Art = &[
    "..kkkk..", ".kuyyyk.", "kuuyyyYk", "kuyyyyYk", "kyyyyYYk", "kyyyYYYk", ".kYYYYk.", "..kkkk..",
];

/// The goal banner: violet, with a gold star.
pub const GOAL_BANNER_0: Art = &[
    "kkkkkkkkkkkkkk",
    "kvvvvvvvvvvvVk",
    "kvvvvvyvvvvvVk",
    "kvvvvyyyvvvvVk",
    "kvyyyyyyyyyvVk",
    "kvvyyyyyyyvvVk",
    "kvvvyyyyyvvvVk",
    "kvvvyyvyyvvvVk",
    "kvvyyvvvyyvvVk",
    "kVVVVVVVVVVVVk",
    "kkkkkkkkkkkkkk",
];

pub const GOAL_BANNER_1: Art = &[
    "kkkkkkkkkkkkk.",
    "kvvvvvvvvvvVkk",
    "kvvvvvyvvvvvVk",
    "kvvvvyyyvvvvVk",
    "kvyyyyyyyyyvVk",
    "kvvyyyyyyyvvVk",
    "kvvvyyyyyvvvVk",
    "kvvvyyvyyvvVk.",
    "kvvyyvvvyyvVk.",
    "kVVVVVVVVVVVk.",
    "kkkkkkkkkkkkk.",
];

// ---------------------------------------------------------------------------
// HUD icons.
// ---------------------------------------------------------------------------

pub const HEART_FULL: Art = &[
    ".kk...kk.",
    "knnk.krrk",
    "knrrkrrRk",
    "krrrrrrRk",
    ".krrrrRk.",
    "..krrRk..",
    "...kRk...",
    "....k....",
];

pub const HEART_EMPTY: Art = &[
    ".kk...kk.",
    "kggk.kgKk",
    "kgKKkKKKk",
    "kKKKKKKKk",
    ".kKKKKKk.",
    "..kKKKk..",
    "...kKk...",
    "....k....",
];

/// Nico's head, for the lives counter.
pub const LIFE: Art = &[
    "..kkkkk..",
    ".khhtttk.",
    "khtttttTk",
    "kTtkkkkkk",
    "kTksskskk",
    "kTksskskk",
    ".kkcsssk.",
    "..kkkkk..",
];

pub const SPEAKER_ON: Art = &[
    "....k.....",
    "...kwk..k.",
    "kkkwwk.k.k",
    "kwwwwk.k.k",
    "kwwwwk.k.k",
    "kkkwwk.k.k",
    "...kwk..k.",
    "....k.....",
];

pub const SPEAKER_OFF: Art = &[
    "....k.....",
    "...kwk....",
    "kkkwwkr..r",
    "kwwwwk.rr.",
    "kwwwwk.rr.",
    "kkkwwkr..r",
    "...kwk....",
    "....k.....",
];

// ---------------------------------------------------------------------------
// Clouds, for the slowest background layer.
// ---------------------------------------------------------------------------

pub const CLOUD_BIG: Art = &[
    "..........wwwww...........",
    "........wwwwwwwww.........",
    "...wwww.wwwwwwwwww........",
    "..wwwwwwwwwwwwwwwww.wwww..",
    ".wwwwwwwwwwwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwwwwwwwwwwwww",
    "WwwwwwwwwwwwwwwwwwwwwwwwwW",
    ".WWwwwwwwWWWwwwwwwwwwWWW..",
    "...WWWWWW...WWWWWWWWW.....",
];

pub const CLOUD_SMALL: Art = &[
    ".....wwww.......",
    "...wwwwwwww.....",
    ".wwwwwwwwwwwwww.",
    "wwwwwwwwwwwwwwww",
    "WwwwwwwwwwwwwwwW",
    ".WWWWwwwwwWWWW..",
];

// ---------------------------------------------------------------------------
// Lola's cat: black, with a violet sheen so it reads on any background. The
// eyes ('i') glow when it is ready: see [`cat_ready_lookup`].
// ---------------------------------------------------------------------------

pub const CAT_SIT: Art = &[
    ".........k...k..",
    "........kqk.kqk.",
    "........kqqqqqk.",
    "........kqiqqik.",
    ".k......kqqqnqk.",
    "kqk......kqqqk..",
    "kqk....kkQqqk...",
    ".kqk..kQQqqqk...",
    "..kqkkQqqqqqk...",
    "...kqqqqqqqqk...",
    "....kqqqkqkqk...",
    "....kkkkkkkkk...",
];

/// Running: gathered, then stretched.
pub const CAT_RUN_0: Art = &[
    "..k........k.k..",
    ".kqk......kqkqk.",
    "kqk.......kqqqqk",
    "kqkkkkkkkkkqiqqk",
    ".kqQQQQQQqqqqqnk",
    "..kqqqqqqqqqkkk.",
    "..kqqqqqqqqqk...",
    "...kqqkkkqqk....",
    "....kqqkqqk.....",
    ".....kkkkk......",
];

pub const CAT_RUN_1: Art = &[
    "...........k.k..",
    "kk........kqkqk.",
    "kqkk......kqqqqk",
    ".kqqkkkkkkkqiqqk",
    "..kqQQQQQqqqqqnk",
    "..kqqqqqqqqqkkk.",
    ".kqqqqqqqqqqqk..",
    ".kqqkkkkkkkqqqk.",
    "kqqk.......kqqk.",
    "kkk.........kk..",
];

/// Airborne: claws out.
pub const CAT_LEAP: Art = &[
    "...........k.k..",
    "..........kqkqk.",
    "k.........kqqqqk",
    "qkkkkkkkkkkqiqqk",
    "kqqqQQQQQqqqqqnk",
    ".kkqqqqqqqqqkkk.",
    "..kqqqqqqqqqqkww",
    ".kqqqkkkkkkqqqqk",
    "kqqkk......kkkww",
    "kkk.............",
];

// ---------------------------------------------------------------------------
// Debris: what enemies, coins and heroes leave behind (see `debris.rs`).
// ---------------------------------------------------------------------------

pub const BIT_SHELL: Art = &[
    "..kkkkkk..",
    ".kvllvvvk.",
    "kvlvvyyvVk",
    "kvvvvyyvVk",
    "kVVVVVVVVk",
    ".kkkkkkkk.",
];

pub const BIT_HEAD: Art = &[
    ".kkk.", //
    "kKKKk", "kwwKk", "kkwKk", ".kkk.",
];

pub const BIT_LEG: Art = &[
    "kk", //
    "kK", "kk", "kk",
];

pub const BIT_BLOB: Art = &[
    ".kkkk.", //
    "knnrrk", "krrrRk", "kRRRRk", ".kkkk.",
];

pub const BIT_SPRING: Art = &[
    ".kWWk.", //
    "kgggk.", ".kWWk.", "kgggk.", "kKKKKk",
];

pub const BIT_COIN: Art = &[
    "uy", //
    "yY",
];

pub const BIT_SCARF: Art = &[
    "ooooo", //
    "oooOO", "OOOOO",
];

/// Lola's palette: Nico's, with the coat, scarf and trousers recoloured
/// (rose coat, gold scarf, denim trousers). Same pictures, same pixels.
pub fn lola_lookup(ch: char) -> Option<crate::render::palette::Rgba> {
    let swapped = match ch {
        't' => [222, 84, 140, 255],
        'T' => [150, 44, 100, 255],
        'h' => [255, 170, 204, 255],
        'o' => [255, 214, 64, 255],
        'O' => [214, 150, 30, 255],
        'p' => [52, 96, 160, 255],
        'P' => [32, 56, 108, 255],
        _ => return crate::render::palette::lookup(ch),
    };
    Some(swapped)
}

/// The cat's palette while it is ready to be called: bright eyes.
pub fn cat_ready_lookup(ch: char) -> Option<crate::render::palette::Rgba> {
    match ch {
        'i' => Some([206, 255, 92, 255]),
        _ => crate::render::palette::lookup(ch),
    }
}

/// Every picture, by name, so the tests can parse them all.
#[cfg(test)]
pub const ALL: &[(&str, Art)] = &[
    ("hero_idle_0", HERO_IDLE_0),
    ("hero_idle_1", HERO_IDLE_1),
    ("hero_walk_0", HERO_WALK_0),
    ("hero_walk_1", HERO_WALK_1),
    ("hero_walk_2", HERO_WALK_2),
    ("hero_walk_3", HERO_WALK_3),
    ("hero_run_0", HERO_RUN_0),
    ("hero_run_1", HERO_RUN_1),
    ("hero_run_2", HERO_RUN_2),
    ("hero_skid", HERO_SKID),
    ("hero_jump", HERO_JUMP),
    ("hero_fall", HERO_FALL),
    ("hero_hurt", HERO_HURT),
    ("hero_dead", HERO_DEAD),
    ("walker_0", WALKER_0),
    ("walker_1", WALKER_1),
    ("walker_flat", WALKER_FLAT),
    ("hopper_idle", HOPPER_IDLE),
    ("hopper_crouch", HOPPER_CROUCH),
    ("hopper_air", HOPPER_AIR),
    ("hopper_flat", HOPPER_FLAT),
    ("coin_0", COIN_0),
    ("coin_1", COIN_1),
    ("coin_2", COIN_2),
    ("ground_top", GROUND_TOP),
    ("ground_fill_a", GROUND_FILL_A),
    ("ground_fill_b", GROUND_FILL_B),
    ("brick", BRICK),
    ("one_way", ONE_WAY),
    ("spikes", SPIKES),
    ("pennant_off", PENNANT_OFF),
    ("pennant_on_0", PENNANT_ON_0),
    ("pennant_on_1", PENNANT_ON_1),
    ("goal_orb", GOAL_ORB),
    ("goal_banner_0", GOAL_BANNER_0),
    ("goal_banner_1", GOAL_BANNER_1),
    ("heart_full", HEART_FULL),
    ("heart_empty", HEART_EMPTY),
    ("life", LIFE),
    ("speaker_on", SPEAKER_ON),
    ("speaker_off", SPEAKER_OFF),
    ("cloud_big", CLOUD_BIG),
    ("cloud_small", CLOUD_SMALL),
    ("cat_sit", CAT_SIT),
    ("cat_run_0", CAT_RUN_0),
    ("cat_run_1", CAT_RUN_1),
    ("cat_leap", CAT_LEAP),
    ("bit_shell", BIT_SHELL),
    ("bit_head", BIT_HEAD),
    ("bit_leg", BIT_LEG),
    ("bit_blob", BIT_BLOB),
    ("bit_spring", BIT_SPRING),
    ("bit_coin", BIT_COIN),
    ("bit_scarf", BIT_SCARF),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::palette;
    use crate::render::pixmap::PixelMap;

    #[test]
    fn every_picture_parses_with_the_palette() {
        for (name, art) in ALL {
            if let Err(err) = PixelMap::parse(art, palette::lookup) {
                panic!("{name}: {err}");
            }
        }
    }

    #[test]
    fn lola_recolours_the_hero_and_keeps_everything_else() {
        assert_ne!(lola_lookup('t'), palette::lookup('t'));
        assert_eq!(lola_lookup('s'), palette::lookup('s'), "skin is shared");
        assert_eq!(lola_lookup('k'), palette::lookup('k'), "outline is shared");
        for (name, art) in ALL.iter().filter(|(n, _)| n.starts_with("hero_")) {
            let nico = PixelMap::parse(art, palette::lookup).unwrap();
            let lola = PixelMap::parse(art, lola_lookup).unwrap_or_else(|e| panic!("{name}: {e}"));
            let differs = (0..nico.height())
                .flat_map(|y| (0..nico.width()).map(move |x| (x, y)))
                .any(|(x, y)| nico.pixel(x, y) != lola.pixel(x, y));
            assert!(differs, "{name} looks the same on Lola");
        }
    }

    #[test]
    fn every_picture_is_listed_in_all() {
        let source = include_str!("art.rs");
        let declared = source
            .lines()
            .filter(|line| line.starts_with("pub const ") && line.ends_with(": Art = &["))
            .count();
        assert_eq!(declared, ALL.len(), "a picture is missing from ALL");
        for (i, (name, _)) in ALL.iter().enumerate() {
            assert!(
                ALL.iter().skip(i + 1).all(|(n, _)| n != name),
                "{name} twice"
            );
        }
    }

    #[test]
    fn hero_frames_share_one_size_so_they_share_one_anchor() {
        let frames = [
            HERO_IDLE_0,
            HERO_IDLE_1,
            HERO_WALK_0,
            HERO_WALK_1,
            HERO_WALK_2,
            HERO_WALK_3,
            HERO_RUN_0,
            HERO_RUN_1,
            HERO_RUN_2,
            HERO_SKID,
            HERO_JUMP,
            HERO_FALL,
            HERO_HURT,
            HERO_DEAD,
        ];
        for frame in frames {
            assert_eq!(frame.len(), 16);
            assert!(frame.iter().all(|row| row.chars().count() == 16));
        }
    }

    #[test]
    fn tiles_fill_exactly_one_cell() {
        for tile in [
            GROUND_TOP,
            GROUND_FILL_A,
            GROUND_FILL_B,
            BRICK,
            ONE_WAY,
            SPIKES,
        ] {
            assert_eq!(tile.len() as f32 * ART_PX, nicolo_bros::game::TILE);
            assert!(tile.iter().all(|row| row.chars().count() == 16));
        }
    }

    #[test]
    fn solid_tiles_have_no_holes() {
        for tile in [GROUND_TOP, GROUND_FILL_A, GROUND_FILL_B, BRICK] {
            assert!(tile.iter().all(|row| !row.contains('.')));
        }
    }
}
