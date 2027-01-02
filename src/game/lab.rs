//! Rooms to try one idea in, outside the campaign: no map leads to them and no
//! save remembers them. `--lab NAME` starts one. They use the level format, so
//! a room that works can move to `worlds/`.

use super::level::{Level, Rules};

/// Every lab: its name on the command line, and its map.
const LABS: [(&str, &str); 4] = [
    ("momentum", include_str!("../../labs/momentum.txt")),
    ("duo", include_str!("../../labs/duo.txt")),
    ("fate", include_str!("../../labs/fate.txt")),
    ("king", include_str!("../../labs/king.txt")),
];

/// The labs' names.
pub fn names() -> impl Iterator<Item = &'static str> {
    LABS.iter().map(|(name, _)| *name)
}

/// The lab called `name`.
pub fn find(name: &str) -> Option<Level> {
    let (name, map) = LABS.iter().find(|(known, _)| *known == name)?;
    // Proved by `every_lab_is_a_valid_level`.
    let level = Level::parse(map).unwrap_or_else(|err| panic!("labs/{name}.txt: {err}"));
    Some(level.with_rules(Rules {
        // The one the learning opponents are tried in.
        adaptive: *name == "king",
        ..Rules::default()
    }))
}
