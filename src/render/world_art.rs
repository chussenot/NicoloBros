//! Pictures for the worlds: the newer enemies, the bosses, ice, and the map.
//! Same rules as [`super::art`].

use super::art::Art;

/// Bat: dark fur and wide wings, up then down.
pub const BAT_0: Art = &[
    ".kkkk..........kkkk.",
    "kvvvvk.k....k.kvvvvk",
    "kvvvvvkVkkkkVkvvvvvk",
    "kvvvvvkVvvVVVkvvvvvk",
    "kvvvvvvvvVVVVvvvvvvk",
    ".kvvvvvVVVVVVvvvvvk.",
    ".kvkkvVVyVVyVVvkvvk.",
    "..k..kVVVVVVVVk.kk..",
    "......kVVVVVVk......",
    "......kVVwVVVk......",
    ".......kVVVVk.......",
    "........kkkk........",
    "....................",
];

pub const BAT_1: Art = &[
    "....................",
    ".......k....k.......",
    "......kVkkkkVk......",
    "......kVvvVVVk......",
    "....kkkvvVVVVkkk....",
    "...kvvvVVVVVVvvvk...",
    "..kvvvVVyVVyVVvvvk..",
    ".kvvvvVVVVVVVVvvvvk.",
    ".kvvvvvVVVVVVvvvvvk.",
    "kvkvvvkVVwVVVvvvkkvk",
    ".k.kvk.kVVVVkkvk..k.",
    "....k...kkkk..k.....",
    "....................",
];

pub const BAT_FLAT: Art = &[
    "...kkkkkkkkkkkkkk...",
    ".kkvvvvVVVVVVVVVVkk.",
    "kVVVVVVyVVVVyVVVVVVk",
    ".kkVVVVVVVVVVVVVVkk.",
    "...kkkkkkkkkkkkkk...",
];

/// Hedgehog: steel quills. Not for stomping.
pub const HEDGEHOG_0: Art = &[
    "....................",
    ".......k..k.........",
    ".....kk9kk8k........",
    "..k.k8k9kk8kk.......",
    ".k9kk88688kk9k......",
    "..k966968bbbk.k.....",
    "..k66bbbb9bbbk8k....",
    ".k6bbbbbbbbbbsssk...",
    ".kbbbbbbbbbbsssksk..",
    ".kbbbbbbbbbsssskssk.",
    ".kbbbbbbbbbssssssSkk",
    "..kbbbbbbBBBsssSSkk.",
    ".k8kbbBBBBBBbSSSk...",
    "..k.kbbBBkkbbkkk....",
    ".....kkkk..kk.......",
];

pub const HEDGEHOG_1: Art = &[
    "....................",
    ".......k..k.........",
    ".....kk9kk8k........",
    "..k.k8k9kk8kk.......",
    ".k9kk88688kk9k......",
    "..k966968bbbk.k.....",
    "..k66bbbb9bbbk8k....",
    ".k6bbbbbbbbbbsssk...",
    ".kbbbbbbbbbbsssksk..",
    ".kbbbbbbbbbsssskssk.",
    ".kbbbbbbbbbssssssSkk",
    "..kbbbbbbBBBsssSSkk.",
    ".k8kbbBBBBBBkSSSk...",
    "..k.kkbBBkbbkkkk....",
    "......kkk.kk........",
];

pub const HEDGEHOG_FLAT: Art = &[
    "..k8kk8kk8kk8k......",
    "..kk8kk8kk8kk8kk....",
    ".k666bbbbbbbbbbbk...",
    "kbbbbbbbbbbbbbbbbk..",
    ".kbbbbbbbbbBBBBBk...",
    "..kkkkkkkkkkkkkk....",
];

/// The beetle king: a walker as big as a boulder, horned and crowned.
pub const BEETLE_KING_0: Art = &[
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "........kkkkkkkkkk..............k.",
    "......kklllllllvvvkkk..kk..k...kWk",
    "....kklllllllvvvvvvvykkyykkyk.kWWk",
    "...klllllllvvvyyvvvvyvkyykkyk.kWWk",
    "..kllllllvvvvyyyyvvvyyyyyyyykkWWWk",
    ".klllllvvvvvvyyyyvvvyuyyryyykkWWk.",
    ".klllvvyyvvvvvyyvvvvYYYYYYYYkWWWk.",
    "klvvvvyyyyvvvvvvvvvvvvvvvkkkWWWWk.",
    "kvvvvvyyyyvvvvvvvvvvvvvvKKKKkWWgk.",
    "kvvvvvvyyvvvvvvvvvvyyvKKKKKKKKgk..",
    "kvvvvvvvvvvvvvvvvvyyyyKKKKKKKKk...",
    "kvvvvvvvvvvvvyyvvvyyyKKKKKKwKwKk..",
    "kvvvvyyvvvvvyyyyvvvyyKKKKKKwwkKk..",
    "kvvvyyyyvvvvyyyyvvvvvKKKKKKwwkKk..",
    "kvvvyyyyvvvvvyyvvvvVVKKKKKKKKKKk..",
    ".kvvvyyvvvvvvvvvvVVVVVKKKKKKKKk...",
    ".kvvvvvvvvvvvvvVVVVVVVKKKKKKKKk...",
    "kVVVVVVVVVVVVVVVVVVVVVVVKKKKkk....",
    ".kkkkkKKkkkkKKkkkkKKkkkkkkkk......",
    ".....kKKk..kKKk..kKKk.............",
    ".....kKKk..kKKk..kKKk.............",
    "....kKKKk..kKKk.kKKKk.............",
    ".....kkk....kk...kkk..............",
];

pub const BEETLE_KING_1: Art = &[
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "........kkkkkkkkkk..............k.",
    "......kklllllllvvvkkk..kk..k...kWk",
    "....kklllllllvvvvvvvykkyykkyk.kWWk",
    "...klllllllvvvyyvvvvyvkyykkyk.kWWk",
    "..kllllllvvvvyyyyvvvyyyyyyyykkWWWk",
    ".klllllvvvvvvyyyyvvvyuyyryyykkWWk.",
    ".klllvvyyvvvvvyyvvvvYYYYYYYYkWWWk.",
    "klvvvvyyyyvvvvvvvvvvvvvvvkkkWWWWk.",
    "kvvvvvyyyyvvvvvvvvvvvvvvKKKKkWWgk.",
    "kvvvvvvyyvvvvvvvvvvyyvKKKKKKKKgk..",
    "kvvvvvvvvvvvvvvvvvyyyyKKKKKKKKk...",
    "kvvvvvvvvvvvvyyvvvyyyKKKKKKwKwKk..",
    "kvvvvyyvvvvvyyyyvvvyyKKKKKKwwkKk..",
    "kvvvyyyyvvvvyyyyvvvvvKKKKKKwwkKk..",
    "kvvvyyyyvvvvvyyvvvvVVKKKKKKKKKKk..",
    ".kvvvyyvvvvvvvvvvVVVVVKKKKKKKKk...",
    ".kvvvvvvvvvvvvvVVVVVVVKKKKKKKKk...",
    "kVVVVVVVVVVVVVVVVVVVVVVVKKKKkk....",
    ".kkkkKKkkkkkkKKkkKKkkkkkkkkk......",
    "....kKKk....kKKkkKKk..............",
    "....kKKk....kKKkkKKk..............",
    "....kKKk...kKKKkkKKk..............",
    ".....kk.....kkk..kk...............",
];

/// The bat queen: wings up, wings down, and folded to rest.
pub const BAT_QUEEN_0: Art = &[
    "..kkkkk...........k..kk..k...........kkkkk..",
    ".kvvvvvkkkkk...k.kykkyykkyk.k...kkkkkvvvvvk.",
    ".kvVVvvvvvvvk.kVkkykkyykkykkVk.kvvvvvvvVVVk.",
    ".kvvvVvvvvvvvkkVVkyyyyyyyykVVkkvvvvvvvVvvvk.",
    ".kvvvvVVvvvvvkkVVkyuyyryyykVVkkvvvvvVVvvvvk.",
    "..kvvvvvVvvvvvkVVVYYYYYYYYVVVkvvvvvVvvvvvk..",
    "..kvvvvvvVVvvvkVVVVvvvVVVVVVVvvvvVVvvvvvvk..",
    "..kvvvvvvvvVvvvVVVvvVVVVVVVVVvvvVvvvvvvvvk..",
    "..kvvkkvvvvvVVvVvvvVVVVVVVVVVvVVvvvvvkkvvk..",
    "...kk..kvvvvvvVvvVVVVVVVVVVVVVvvvvvvk..kk...",
    ".......kvvvvvvvVVyyVVVVVVyyVVvvvvvvvk.......",
    ".......kvvvvkvvVVyrVVVVVVryVVvvkvvvvk.......",
    "........kvkk.kvVVyyVlllvVyyVVvk.kkvk........",
    ".........k...kvVVVlllvvvvvVVVk....k.........",
    "..............kVVVlvvvvvvvVVVk..............",
    "..............kVVVvvwvvwvvVVVk..............",
    "..............kVVVvvwvvwvvVVVk..............",
    "...............kVVvvvvvvvvVVk...............",
    "................kVvvvvvvvvVk................",
    ".................kVVvvvvVVk.................",
    "..................kVVVVVVk..................",
    "...................kkkkkk...................",
    "............................................",
    "............................................",
];

pub const BAT_QUEEN_1: Art = &[
    "..................k..kk..k..................",
    "...............k.kykkyykkyk.k...............",
    "..............kVkkykkyykkykkVk..............",
    "..............kVVkyyyyyyyykVVk..............",
    "..............kVVkyuyyryyykVVk..............",
    "..............kVVVYYYYYYYYVVVk..............",
    "..............kVVVVvvvVVVVVVVk..............",
    ".........kkk..kVVVvvVVVVVVVVVk..kkk.........",
    "........kvvvkkkVvvvVVVVVVVVVVkkkvvvk........",
    "......kkvvvvvvvvvVVVVVVVVVVVVvvvvvvvkk......",
    ".....kvvvvvvvvvVVyyVVVVVVyyVVvvvvvvvvvk.....",
    "...kkvvvvvvvvVVVVyrVVVVVVryVVVVvvvvvvvvkk...",
    "..kvvvvvvVVVVVvVVyyVlllvVyyVVvVVVVVvvvvvvk..",
    ".kvvvVVVVVvvvvvVVVlllvvvvvVVVvvvvvVVVVVvvvk.",
    ".kVVVVvvvvvvvvvVVVlvvvvvvvVVVvvvvvvvvvVVVVk.",
    ".kVkvvvvvvvvvvvVVVvvwvvwvvVVVvvvvvvvvvvvkkVk",
    "..kkvvvvkvvvvvvVVVvvwvvwvvVVVvvvvvvvvvvvk.k.",
    "...kvvvk.kvvvvkkVVvvvvvvvvVVkvvvvvkkvvvk....",
    "....kvk...kvvk..kVvvvvvvvvVk.kvvvk..kvvk....",
    ".....k.....kk....kVVvvvvVVk...kvk....kvk....",
    "..................kVVVVVVk.....k......k.....",
    "...................kkkkkk...................",
    "............................................",
    "............................................",
];

pub const BAT_QUEEN_REST: Art = &[
    "..................k..kk..k..................",
    "...............k.kykkyykkyk.k...............",
    "..............kVkkykkyykkykkVk..............",
    "..............kVVkyyyyyyyykVVk..............",
    "..............kVVkyuyyryyykVVk..............",
    "..............kVVVYYYYYYYYVVVk..............",
    "..............kVVVVvvvVVVVVVVk..............",
    ".............kkVVVvvVVVVVVVVVkk.............",
    "............kvvVvvvVVVVVVVVVVvvk............",
    "...........kvvvvvVVVVVVVVVVVVvvk............",
    "...........kvvvVVVVVVVVVVVVVVvvvk...........",
    "...........kvvvVVwVwVVVVwVwVVvvvk...........",
    "..........kvvvvVVVwVlllvVwVVVvvvk...........",
    "..........kvvvvVVVlllvvvvvVVVvvvvk..........",
    "..........kvvvvVVVlvvvvvvvVVVvvvvk..........",
    "..........kvvvvVVVvvwvvwvvVVVvvvvk..........",
    "...........kvvvVVVvvwvvwvvVVVvvvk...........",
    "...........kvvvvVVvvvvvvvvVVvvvvk...........",
    "...........kvvvvvVvvvvvvvvVvvvvvk...........",
    "............kvvkkvVVvvvvVVvkkvvk............",
    "............kvk..kvVVVVVVvk..kvk............",
    ".............k....kkkkkkkk....k.............",
    "............................................",
    "............................................",
];

/// The hedgehog king, walking, and rolled up (drawn turning).
pub const SPINE_KING_0: Art = &[
    "..................................",
    "...........k......................",
    "..........k8k..k....k.............",
    ".......k..k8k.k9k..k8k............",
    "......k9k.k88kk9k.k8k.............",
    "......k99kk88k99kk88k..k..........",
    "....k..k99k88999kk88k.k9k.k.......",
    "...k8kkk98988999988ykkyykkyk......",
    "...k888k96866966bbby99yykkyk......",
    "k...k886668669bb8bbyyyyyyyyk......",
    "9kkkkk696688b9b8bbbyuyyryyyk......",
    "kk99966699bbbbb8bb9YYYYYYYYk......",
    "..k966bbb9bbbbbb99bbbbbbkkkk......",
    "..k68888bbbbbbbbbbbbbbsbssssk.....",
    "kkkbbbb88bbbbbbbbbbbbsssbssssk....",
    "888bbbbbbbbbbbbbbbbbssssswksssk...",
    "kkkbbbb99bbbbbbbbbbsssssskkssssk..",
    "..kbb99bbbbbbbbbbbbsssssskksssskk.",
    ".kkbbbbbbbbbbbbbbbbssssssssssskkkk",
    "k999bbbbbbbbbbbbbbBsssssssssSSkkkk",
    ".kkkkbbbbbbbbbbbBBBBssssssSSSSkkk.",
    ".....kbbbbbbbBBBBBBBBsssSSSSSSk...",
    "......kbbbbBBBBBBBBBBbSSSSSSkk....",
    ".......kbBBBBBBBBBBbbbkkkkkk......",
    ".......kbbbbkkkkkkbbbbk...........",
    "........kkkk......kkkk............",
    "..................................",
];

pub const SPINE_KING_1: Art = &[
    "..................................",
    "...........k......................",
    "..........k8k..k....k.............",
    ".......k..k8k.k9k..k8k............",
    "......k9k.k88kk9k.k8k.............",
    "......k99kk88k99kk88k..k..........",
    "....k..k99k88999kk88k.k9k.k.......",
    "...k8kkk98988999988ykkyykkyk......",
    "...k888k96866966bbby99yykkyk......",
    "k...k886668669bb8bbyyyyyyyyk......",
    "9kkkkk696688b9b8bbbyuyyryyyk......",
    "kk99966699bbbbb8bb9YYYYYYYYk......",
    "..k966bbb9bbbbbb99bbbbbbkkkk......",
    "..k68888bbbbbbbbbbbbbbsbssssk.....",
    "kkkbbbb88bbbbbbbbbbbbsssbssssk....",
    "888bbbbbbbbbbbbbbbbbssssswksssk...",
    "kkkbbbb99bbbbbbbbbbsssssskkssssk..",
    "..kbb99bbbbbbbbbbbbsssssskksssskk.",
    ".kkbbbbbbbbbbbbbbbbssssssssssskkkk",
    "k999bbbbbbbbbbbbbbBsssssssssSSkkkk",
    ".kkkkbbbbbbbbbbbBBBBssssssSSSSkkk.",
    ".....kbbbbbbbBBBBBBBBsssSSSSSSk...",
    "......kbbbbBBBBBBBBBBkSSSSSSkk....",
    ".......kkBBBBBBBBBBbk.kkkkkk......",
    ".........kbbbbkkbbbbk.............",
    "..........kkkk..kkkk..............",
    "..................................",
];

pub const SPINE_BALL: Art = &[
    "............k...............",
    "...........k8k...k..........",
    ".......kk..k88k.k9k.........",
    "......k99k.k88kk99k...k.....",
    ".......k99k6666669k.kk8k....",
    "...kk..k9666666bbbbk88k.....",
    "..k88kk666669bbbbbbbb8k.....",
    "...k8866666b9bbbbbbbbbk.....",
    "....k86666bb9bbbb8bbbbkkk...",
    "....k666bbbb99bb8bbbbbb99k..",
    ".kkkk6bb8bbbbbbb8bbbbbb9k...",
    "k999bbbbb88bssssbbbbbbbbk...",
    ".kk9bbbbbbbssssssb9999bbkk..",
    "...kbbbbbbbssssssb9bbbbb88k.",
    "...kbbbbb9bsssssSbbbbbbb88k.",
    ".kk8bb9999bssssSSbbbbbBBkk..",
    "k888bbbbbbbbsSSSb88bbBBBk...",
    ".kkkkbbbbbb8bbbbbbb8BBB8k...",
    "....kbbbbbb8bb99bBBBBBB88k..",
    "....k9bbbb8bbbb9BBBBBBkkk...",
    "...k99bbbbbbbBB9BBBBBBk.....",
    "..k99kkbbbbbBBB9BBBBB9k.....",
    "...kk..k8bBBBBBBBBBk99k.....",
    ".......k88kBBBBBB8k.kk9k....",
    "......k88k.k99kk88k...k.....",
    ".......kk..k99k.k8k.........",
    "...........k9k...k..........",
    "............k...............",
];

/// Pieces of the newer enemies: a wing, a quill, a crown.
pub const BIT_WING: Art = &["...QQQ.", "QQQQQQ.", "QQQQQQ.", ".Q..Q..", "......."];

pub const BIT_SPIKE: Art = &[".8.", ".8.", ".8.", ".8.", "889", "889"];

pub const BIT_CROWN: Art = &["y..yy..y", "y..yy..y", "yyyyyyyy", "yuyyryyy", "YYYYYYYY"];

/// Ice: a pale slab with a bright top and slanting glints.
pub const ICE: Art = &[
    "%%%%%%%%%%%%%%%%",
    "%%%%%%%%%%%%%%%%",
    "&&&&&&&&&&&&&&&&",
    "&&&&&&&&&&&&&&&&",
    "&&&%&&&&&&&&&&&&",
    "&&%&&&&&&&&&&&&&",
    "&%&&&&&&%&&&&&&&",
    "%&&&&&&%&&&&&&&&",
    "&&&&&&%&&&&&&%&%",
    "&&&&&%&&&&&&%&&&",
    "&&&&%&&&&&&%&&&&",
    "&&&&&&&&&&%&&&&&",
    "&&&&&&&&&%&&&&&&",
    "&&&&&$&&&&&&&&&&",
    "$&&&&&&&&&$&&&&$",
    "$$$$$$$$$$$$$$$$",
];

/// A spring: a gold plate on a steel coil, in a dark well.
pub const SPRING: Art = &[
    "kyuuuuuuuuuuuuyk",
    "kyyyyyyyyyyyyyyk",
    "kYYYYYYYYYYYYYYk",
    "kkkkkkkkkkkkkkkk",
    "KKKk88888888kKKK",
    "KKKKkkkkkk99KKKK",
    "KKKK9999999kKKKK",
    "KKK88kkkkkkkKKKK",
    "KKKk88888888kKKK",
    "KKKKkkkkkk99KKKK",
    "KKKK9999999kKKKK",
    "KKK88kkkkkkkKKKK",
    "KKKk88888888kKKK",
    "kkkkkkkkkkkkkkkk",
    "KggggggggggggggK",
    "kkkkkkkkkkkkkkkk",
];

/// A closed gate: two steel bars and a crosspiece, one above another.
pub const GATE: Art = &[
    "..k89k....k89k..",
    "..k89k....k89k..",
    "..k89k....k89k..",
    "kkkkkkkkkkkkkkkk",
    "k88888888888888k",
    "k99999999999999k",
    "kkkkkkkkkkkkkkkk",
    "..k89k....k89k..",
    "..k89k....k89k..",
    "..k89k....k89k..",
    "..k89k....k89k..",
    "..k89k....k89k..",
    "..k89k....k89k..",
    "..k89k....k89k..",
    "..k89k....k89k..",
    "..k89k....k89k..",
];

/// A bet: a golden frame around the dark, with room for nothing but chance.
pub const BET: Art = &[
    "kkkkkkkkkkkkkkkk",
    "kyuuuuuuuuuuuyzk",
    "kuYYYYYYYYYYYYzk",
    "kuYkkkkkkkkkkYzk",
    "kuYkKKKKKKKKkYzk",
    "kuYkKKKKKKKKkYzk",
    "kuYkKKKKKKKKkYzk",
    "kuYkKKKKKKKKkYzk",
    "kuYkKKKKKKKKkYzk",
    "kuYkKKKKKKKKkYzk",
    "kuYkKKKKKKKKkYzk",
    "kuYkKKKKKKKKkYzk",
    "kuYkkkkkkkkkkYzk",
    "kuYYYYYYYYYYYYzk",
    "kyzzzzzzzzzzzzzk",
    "kkkkkkkkkkkkkkkk",
];

/// Dice: a die in a hat, all smiles.
pub const DICE_0: Art = &[
    "......kkkkkkk.......",
    "......kPPPPPk.......",
    "......kyyyyyk.......",
    "....kkkkkkkkkkk.....",
    "...kwwwwwwwwwwwk....",
    "..kwwwwwwwwwwwWk....",
    "..kwwkkwwwkkwwWk....",
    "..kwwkkwwwkkwwWk....",
    "..kwwwwwwwwwwwWk....",
    "..kcwwwwwwwwwcWk....",
    "..kwwkwwwwwkwwWk....",
    "..kwwwkkkkkwwwWk....",
    "..kwwwwwwwwwwWWk....",
    "..kWWWWWWWWWWWgk....",
    "...kkkkkkkkkkkk.....",
    "....kk.....kk.......",
    "....kpk....kpk......",
    "...kkkk...kkkk......",
];

/// Dice, blinking.
pub const DICE_1: Art = &[
    "......kkkkkkk.......",
    "......kPPPPPk.......",
    "......kyyyyyk.......",
    "....kkkkkkkkkkk.....",
    "...kwwwwwwwwwwwk....",
    "..kwwwwwwwwwwwWk....",
    "..kwwwwwwwwwwwWk....",
    "..kwwkkwwwkkwwWk....",
    "..kwwwwwwwwwwwWk....",
    "..kcwwwwwwwwwcWk....",
    "..kwwkwwwwwkwwWk....",
    "..kwwwkkkkkwwwWk....",
    "..kwwwwwwwwwwWWk....",
    "..kWWWWWWWWWWWgk....",
    "...kkkkkkkkkkkk.....",
    "....kk.....kk.......",
    "....kpk....kpk......",
    "...kkkk...kkkk......",
];

/// An open gate: the foot of the bars, hanging from the wall above.
pub const GATE_OPEN: Art = &[
    "kkkkkkkkkkkkkkkk",
    "k88888888888888k",
    "k99999999999999k",
    "kkkkkkkkkkkkkkkk",
    "..k89k....k89k..",
    "...kk......kk...",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

/// A plate, raised: in Nico's teal, for it is his to press.
pub const PLATE: Art = &[
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "..kkkkkkkkkkkk..",
    ".khhhhhhhhhhhhk.",
    ".kttttttttttttk.",
    ".kTTTTTTTTTTTTk.",
    "kkkkkkkkkkkkkkkk",
    "kggggggggggggggk",
];

/// A plate with Nico on it.
pub const PLATE_DOWN: Art = &[
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".kkkkkkkkkkkkkk.",
    "kkttttttttttttkk",
    "kggggggggggggggk",
];

/// A cracked block: pale stone split by a wide black crack, corners missing.
pub const CRACKED: Art = &[
    "..kkkkkkkkkkkk..",
    ".k999999k99999k.",
    "k99888889k88889k",
    "k988888k8888888k",
    "k98888k88888888k",
    "k98888kk8888k88k",
    "k988888kk88k888k",
    "k8888888kkk8888k",
    "k88k88888kk8888k",
    "k888kkkkkk88888k",
    "k88888888k88888k",
    "k8888888k888888k",
    "k88888kk8888K88k",
    "kK888k8888888KKk",
    ".kKKKKkKKKKKKKk.",
    "..kkkkkkkkkkkk..",
];

/// The world map: scenery, places and stars.
pub const MAP_TREE: Art = &[
    "......kkkk......",
    "....kkfffekk....",
    "...kfffeeeeek...",
    "..kffeeeeeeeek..",
    ".kfeeeeeeeeeeek.",
    ".keeeeeeeeeeeek.",
    ".keeeeeeeeeeeek.",
    ".keeeeeeeeeeeEk.",
    ".keeeeeeeeeEEEk.",
    "..keeeeeeEEEEk..",
    "...keeeEEEEEk...",
    "....kkEEEEkk....",
    "......kbbk......",
    "......kbbk......",
    "......kbbk......",
    ".......kk.......",
];

pub const MAP_PEAK: Art = &[
    "................",
    ".......kk.......",
    "......kwwk......",
    "......kwwk......",
    ".....kwwwwk.....",
    ".....kwgKwk.....",
    "....kgggKKKk....",
    "....kgggKKKk....",
    "...kggggKKKKk...",
    "..kgggggKKKKgk..",
    "..kggggggKKKKk..",
    ".kgggggggKKKKKk.",
    ".kgggggggKKKKKk.",
    "kggggggggKKKKKKk",
    "kggggggggKKKKKKk",
    ".kkkkkkkkkkkkkk.",
];

pub const MAP_WATER: Art = &[
    "@@@@@@@@@@@@@@@@",
    "@@@@@@@@@@@@@@@@",
    "@@@@@@@@@@@@@@@@",
    "@@@~@~@@@@@@@@@@",
    "@@~@~@@@@@@@@@@@",
    "@@@@@@@@@@@@@@@@",
    "@@@@@@@@@@@@@@@@",
    "@@@@@@@@@@@@@@@@",
    "@@@@@@@@@@@@@@@@",
    "@@@@@@@@@@~@~@@@",
    "@@@@@@@@@~@~@@@@",
    "@@@@@@@@@@@@@@@@",
    "@@@@~@@@@@@@@@@@",
    "@@@~@~@@@@@@@@@@",
    "@@@@@@@@@@@@@@@@",
    "@@@@@@@@@@@@@@@@",
];

pub const MAP_GATE: Art = &[
    "................",
    ".....kkkkkk.....",
    "....kWWWWggk....",
    "...kWWWgggggk...",
    "..kWWggggggggk..",
    ".kWgggkkkkggggk.",
    ".kgggkkkkkkgggk.",
    ".kgggkkkkkkgggk.",
    ".kgggkkkkkkgggk.",
    ".kgggkkkkkkgggk.",
    ".kgggkkkkkkgggk.",
    ".kgggkkkkkkgggk.",
    ".kgggkkkkkkgggk.",
    ".kgggkkkkkkgggk.",
    ".kgggkkkkkkgggk.",
    "..kkkkkkkkkkkk..",
];

pub const NODE_SHUT: Art = &[
    "...kkkkkkkk...",
    "..kWWWWggggk..",
    ".kWWggggggggk.",
    "kggggggggggggk",
    "kggggggggggggk",
    "kggggggggggggk",
    "kKggggggggggKk",
    ".kKKKggggKKKk.",
    "..kKKKKKKKKk..",
    "...kkkkkkkk...",
];

pub const NODE_OPEN: Art = &[
    "...kkkkkkkk...",
    "..knnnnrrrrk..",
    ".knnrrrrrrrrk.",
    "krrrrrrrrrrrrk",
    "krrrrrrrrrrrrk",
    "krrrrrrrrrrrrk",
    "kRrrrrrrrrrrRk",
    ".kRRRrrrrRRRk.",
    "..kRRRRRRRRk..",
    "...kkkkkkkk...",
];

pub const NODE_DONE: Art = &[
    "...kkkkkkkk...",
    "..kuuuuyyyyk..",
    ".kuuyyyyyyyyk.",
    "kyyyyyyyyyyyyk",
    "kyyyyyyyyyyyyk",
    "kyyyyyyyyyyyyk",
    "kYyyyyyyyyyyYk",
    ".kYYYyyyyYYYk.",
    "..kYYYYYYYYk..",
    "...kkkkkkkk...",
];

pub const NODE_STAR: Art = &[
    "................",
    ".......kk.......",
    "......kyyk......",
    "......kyyk......",
    "......kyuk......",
    "..kkkkyyyykkkk..",
    ".kyyyyyuyyyyyyk.",
    "..kyyyyuyyyyyk..",
    "...kkyyyyyykk...",
    "....kyyyyyyk....",
    "....kyyyyyyk....",
    "...kyyykkyyyk...",
    "...kyyk..kyyk...",
    "....kk....kk....",
    "................",
    "................",
];

/// Every picture above, for the tests.
#[cfg(test)]
pub const ALL: &[(&str, Art)] = &[
    ("bat_0", BAT_0),
    ("bat_1", BAT_1),
    ("bat_flat", BAT_FLAT),
    ("hedgehog_0", HEDGEHOG_0),
    ("hedgehog_1", HEDGEHOG_1),
    ("hedgehog_flat", HEDGEHOG_FLAT),
    ("beetle_king_0", BEETLE_KING_0),
    ("beetle_king_1", BEETLE_KING_1),
    ("bat_queen_0", BAT_QUEEN_0),
    ("bat_queen_1", BAT_QUEEN_1),
    ("bat_queen_rest", BAT_QUEEN_REST),
    ("spine_king_0", SPINE_KING_0),
    ("spine_king_1", SPINE_KING_1),
    ("spine_ball", SPINE_BALL),
    ("bit_wing", BIT_WING),
    ("bit_spike", BIT_SPIKE),
    ("bit_crown", BIT_CROWN),
    ("ice", ICE),
    ("spring", SPRING),
    ("cracked", CRACKED),
    ("gate", GATE),
    ("bet", BET),
    ("dice_0", DICE_0),
    ("dice_1", DICE_1),
    ("gate_open", GATE_OPEN),
    ("plate", PLATE),
    ("plate_down", PLATE_DOWN),
    ("map_tree", MAP_TREE),
    ("map_peak", MAP_PEAK),
    ("map_water", MAP_WATER),
    ("map_gate", MAP_GATE),
    ("node_shut", NODE_SHUT),
    ("node_open", NODE_OPEN),
    ("node_done", NODE_DONE),
    ("node_star", NODE_STAR),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::art::ART_PX;
    use crate::render::palette;
    use crate::render::pixmap::PixelMap;
    use nicolo_bros::game::{BossKind, EnemyKind};

    #[test]
    fn every_picture_parses_and_is_listed() {
        for (name, art) in ALL {
            if let Err(err) = PixelMap::parse(art, palette::lookup) {
                panic!("{name}: {err}");
            }
        }
        let declared = include_str!("world_art.rs")
            .lines()
            .filter(|line| line.starts_with("pub const ") && line.contains(": Art = &["))
            .count();
        assert_eq!(declared, ALL.len(), "a picture is missing from ALL");
    }

    #[test]
    fn creatures_are_about_the_size_of_their_boxes() {
        let fits = |art: Art, (w, h): (f32, f32)| {
            let (aw, ah) = (
                art[0].chars().count() as f32 * ART_PX,
                art.len() as f32 * ART_PX,
            );
            // A little larger than what hurts is fair; smaller is not.
            assert!(aw >= w && ah >= h - 4.0, "{aw} x {ah} for {w} x {h}");
            assert!(
                aw <= w + 32.0 && ah <= h + 20.0,
                "{aw} x {ah} for {w} x {h}"
            );
        };
        fits(BAT_0, EnemyKind::Bat.size());
        fits(HEDGEHOG_0, EnemyKind::Hedgehog.size());
        fits(BEETLE_KING_0, BossKind::Beetle.size());
        fits(BAT_QUEEN_0, BossKind::Bat.size());
        fits(SPINE_KING_0, BossKind::Hedgehog.size());
        fits(SPINE_BALL, BossKind::Hedgehog.size());
    }

    #[test]
    fn ice_is_a_whole_tile_without_holes() {
        assert_eq!(ICE.len() as f32 * ART_PX, nicolo_bros::game::TILE);
        assert!(ICE
            .iter()
            .all(|r| r.chars().count() == 16 && !r.contains('.')));
    }
}
