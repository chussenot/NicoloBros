//! Who is in the world, and how the hero nobody plays keeps up.
//!
//! The helper has the same body and the same physics as any hero, and a few
//! simple rules for keys: [`follow`]. Where the rules are not enough, the world
//! brings them back beside the hero who is played, so they can never be a burden.

use super::character::Character;
use super::level::{Level, Tile};
use super::physics::tile_coord;
use super::player::{Player, WALK_SPEED};
use super::Input;

/// Who plays a run.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash,
)]
pub struct Party {
    /// The hero played first, or the only one.
    pub lead: Character,
    /// The other hero comes along.
    pub both: bool,
    /// A second player plays the other hero. Means nothing without `both`.
    pub two_players: bool,
}

impl Party {
    pub fn alone(lead: Character) -> Party {
        Party {
            lead,
            both: false,
            two_players: false,
        }
    }

    pub fn both(lead: Character) -> Party {
        Party {
            both: true,
            ..Party::alone(lead)
        }
    }

    /// The first player plays `lead`, the second one the other hero.
    pub fn two_players(lead: Character) -> Party {
        Party {
            two_players: true,
            ..Party::both(lead)
        }
    }

    /// On the title screen: one hero, both, two players, and round again; or back.
    pub(crate) fn turn(self, forward: bool) -> Party {
        let ways = [
            Party::alone(self.lead),
            Party::both(self.lead),
            Party::two_players(self.lead),
        ];
        let now = ways.iter().position(|way| *way == self).unwrap_or(0);
        ways[(now + if forward { 1 } else { 2 }) % 3]
    }
}

impl From<Character> for Party {
    fn from(lead: Character) -> Party {
        Party::alone(lead)
    }
}

/// The helper comes back to the played hero after this many ticks in a row out
/// of reach (1.5 s).
pub const HELPER_PATIENCE: u32 = 180;
/// Out of reach: further than this from the played hero, px. A tile up or
/// down is beside them; a jump up is not.
pub const HELPER_REACH_X: f32 = 128.0;
pub const HELPER_REACH_Y: f32 = 36.0;

/// With two players, the second one's hero comes back to the first one's from further
/// than this, px: 16 tiles along and 8 up or down. The camera looks at the middle, so
/// both are on the screen, and each sees what comes.
pub const TETHER_X: f32 = 512.0;
pub const TETHER_Y: f32 = 256.0;

/// A slam that lands this near Lola throws her up, centre to centre, px: anywhere
/// the helper rests once they caught up, and a little more.
pub const LAUNCH_REACH: f32 = 72.0;
/// Her feet may be this much higher or lower than his, px.
pub const LAUNCH_REACH_Y: f32 = 20.0;
/// Or this much higher in a jump she has just started, px: about 10 ticks of it.
pub const LAUNCH_GRACE: f32 = 64.0;

/// Resting, the helper keeps between these distances of the played hero, px.
const NEAR: f32 = 24.0;
const FAR: f32 = 56.0;
/// Further than this, they run.
const RUN_FROM: f32 = 120.0;
/// How far ahead they look for a wall or a hole, px.
const AHEAD: f32 = 10.0;
/// A drop of this many tiles or less is walked into, not jumped over.
const STEP_DOWN: i32 = 4;

/// The hero who is not played, or whom the second player plays.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Partner {
    pub(crate) hero: Player,
    /// The second player plays them.
    pub(crate) played: bool,
    /// The second player's stomps in a row.
    pub(crate) stomp_chain: u32,
    /// Told to stay put.
    pub(crate) wait: bool,
    /// Ticks in a row out of reach.
    pub(crate) lost: u32,
    /// Fallen out of the level.
    pub(crate) away: bool,
}

impl Partner {
    /// Standing where `beside` stands.
    pub(crate) fn join(character: Character, played: bool, beside: &Player) -> Partner {
        let mut hero = Player::spawn_as(beside.feet(), character);
        hero.facing = beside.facing();
        // On a moving platform they have not stood on the level either.
        (hero.riding, hero.stood) = (beside.riding, beside.stood);
        Partner {
            hero,
            played,
            stomp_chain: 0,
            wait: false,
            lost: 0,
            away: false,
        }
    }

    /// One step on their own. What they do is not heard.
    pub(crate) fn step(&mut self, lead: &Player, level: &Level, platform_clock: u32) {
        let input = if self.wait {
            Input::default()
        } else {
            follow(&self.hero, lead, level)
        };
        self.hero
            .update(level, platform_clock, &input, &mut Vec::new());
        self.away = self.hero.aabb().top() > level.height_px();
        self.lost = if self.wait || self.keeps_up(lead) {
            0
        } else {
            self.lost + 1
        };
    }

    /// Standing near `lead`, or on the way there: hopping at a wall or under
    /// a ledge is neither.
    fn keeps_up(&self, lead: &Player) -> bool {
        let (me, them) = (self.hero.feet(), lead.feet());
        let gap = them.x - me.x;
        let walking = self.hero.velocity().x * gap.signum() > WALK_SPEED * 0.5;
        self.hero.on_ground()
            && (me.y - them.y).abs() <= HELPER_REACH_Y
            && gap.abs() <= HELPER_REACH_X
            && (gap.abs() <= FAR || walking)
    }

    /// Only coming back beside the played hero helps now.
    pub(crate) fn is_lost(&self) -> bool {
        self.away || self.lost >= HELPER_PATIENCE
    }
}

/// The keys for a helper on their way to `lead`.
pub(crate) fn follow(hero: &Player, lead: &Player, level: &Level) -> Input {
    let (me, them) = (hero.feet(), lead.feet());
    let gap = them.x - me.x;
    let toward = if gap < 0.0 { -1.0 } else { 1.0 };
    let above = lead.on_ground() && me.y - them.y > HELPER_REACH_Y;
    // Spikes are no place to rest: nobody can switch to a hero in them.
    let leaving = gap.abs() > FAR || above || in_spikes(hero, level);
    let (dir, run) = if leaving {
        (toward, gap.abs() > RUN_FROM)
    } else if gap.abs() < NEAR && hero.on_ground() && lead.on_ground() {
        // Makes room, where there is some; behind, from the very same place.
        let away = if gap == 0.0 {
            -lead.facing().sign()
        } else {
            -toward
        };
        let free = [away, -away].into_iter().find(|dir| {
            !wall(hero, level, *dir) && !hole(hero, level, *dir, 0) && !spikes(hero, level, *dir)
        });
        (free.unwrap_or(0.0), false)
    } else {
        (0.0, false)
    };
    let jump = hero.on_ground()
        && (above || leaving && (wall(hero, level, dir) || hole(hero, level, dir, STEP_DOWN)));
    Input {
        left: dir < 0.0,
        right: dir > 0.0,
        run,
        jump: jump || !hero.on_ground() && hero.velocity().y < 0.0,
        jump_pressed: jump,
        ..Input::default()
    }
}

fn spikes(hero: &Player, level: &Level, dir: f32) -> bool {
    let (top, bottom) = hero.aabb().tile_rows();
    (top..=bottom).any(|row| level.tile(ahead(hero, dir), row) == Tile::Spikes)
}

fn in_spikes(hero: &Player, level: &Level) -> bool {
    let (left, right) = hero.aabb().tile_cols();
    let (top, bottom) = hero.aabb().tile_rows();
    (left..=right).any(|col| (top..=bottom).any(|row| level.tile(col, row) == Tile::Spikes))
}

/// The column just ahead of `hero`, going `dir`.
fn ahead(hero: &Player, dir: f32) -> i32 {
    let body = hero.aabb();
    tile_coord(body.center_x() + dir * (body.w * 0.5 + AHEAD))
}

fn wall(hero: &Player, level: &Level, dir: f32) -> bool {
    let (top, bottom) = hero.aabb().tile_rows();
    (top..=bottom).any(|row| level.is_solid(ahead(hero, dir), row))
}

/// Nothing to stand on ahead, `down` tiles below or less.
fn hole(hero: &Player, level: &Level, dir: f32, down: i32) -> bool {
    let floor = tile_coord(hero.aabb().bottom() + 1.0);
    (floor..=floor + down).all(|row| !level.supports(ahead(hero, dir), row))
}
