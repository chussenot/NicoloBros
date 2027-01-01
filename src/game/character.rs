//! The playable characters and the numbers of the one ability that differs.
//! The design, with the reasons, is in `docs/characters.md`.

use super::TICK;

/// Who the player is. Both walk, run and jump identically; only Lola can dash.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash,
)]
pub enum Character {
    #[default]
    Nico,
    Lola,
}

impl Character {
    /// Every character, in the order the title screen lists them.
    pub const ALL: [Character; 2] = [Character::Nico, Character::Lola];

    /// The name shown on screen.
    pub fn name(self) -> &'static str {
        match self {
            Character::Nico => "Nico",
            Character::Lola => "Lola",
        }
    }
}

/// Length of a dash in ticks (0.2 s).
pub const DASH_TICKS: u32 = 24;
/// Horizontal speed during a dash, px/s, in the facing direction.
pub const DASH_SPEED: f32 = 480.0;
/// Distance covered by an unobstructed dash, px (3 tiles).
pub const DASH_DISTANCE: f32 = DASH_SPEED * DASH_TICKS as f32 * TICK;
/// Ticks after a dash ends (for any reason) before the next can start (0.5 s).
pub const DASH_COOLDOWN_TICKS: u32 = 60;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_nico_and_all_lists_both() {
        assert_eq!(Character::default(), Character::Nico);
        assert_eq!(Character::ALL.map(Character::name), ["Nico", "Lola"]);
    }

    #[test]
    fn dash_is_three_tiles() {
        assert!((DASH_DISTANCE - 96.0).abs() < 1e-3);
    }
}
