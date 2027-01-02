//! Zones: places that are not decided yet. A hero near enough decides them, by
//! looking; what comes out is drawn from the zone's own table.

use std::sync::Arc;

use super::chance::Streams;
use super::character::Character;
use super::level::{Level, Tile, TILE};
use super::physics::{Aabb, Vec2};
use super::player::Player;
use crate::events::GameEvent;

/// How near a zone Nico resolves it, from his centre to its edge, px (10 tiles). Below
/// him, twice that: falls and slams are faster than any run. It leaves him more than half a
/// second in every case, which a test plays.
pub const NICO_SIGHT: f32 = 10.0 * TILE;
/// And Lola (16 tiles): about what the screen shows ahead of her.
pub const LOLA_SIGHT: f32 = 16.0 * TILE;
/// A zone waits while a hero somebody plays is this near one of its cells, px: nothing
/// appears under the feet of who has just jumped out of it. Every start and checkpoint is further.
pub const CLEARANCE: f32 = 4.0 * TILE;

/// What is known of a zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneState {
    /// Air so far, and anything of its table next.
    Unobserved,
    /// Drawn: its cells are this.
    Observed(Tile),
}

/// The chance in a world: its random numbers, and what they made of its zones.
#[derive(Clone, Debug, PartialEq)]
pub struct Fate {
    pub(crate) streams: Streams,
    /// In the order of [`Level::zones`].
    zones: Vec<ZoneState>,
}

impl Fate {
    pub(crate) fn new(level: &Level, seed: u64) -> Fate {
        Fate {
            streams: Streams::new(seed),
            zones: vec![ZoneState::Unobserved; level.zones().len()],
        }
    }

    /// The states of the level's zones, in the order of [`Level::zones`].
    pub fn zones(&self) -> &[ZoneState] {
        &self.zones
    }

    /// Resolves the zones one of the `heroes` sees. One with any of the `bodies` in it
    /// waits until they are out: nothing appears upon anybody.
    pub(crate) fn look<'a>(
        &mut self,
        level: &mut Arc<Level>,
        heroes: impl Iterator<Item = &'a Player> + Clone,
        bodies: impl Iterator<Item = Aabb> + Clone,
        events: &mut Vec<GameEvent>,
    ) {
        for i in 0..self.zones.len() {
            if self.zones[i] != ZoneState::Unobserved {
                continue;
            }
            let zone = &level.zones()[i];
            let area = zone.area();
            if !heroes.clone().any(|hero| sees(hero, &area)) || zone.holds(bodies.clone()) {
                continue;
            }
            let tile = zone.table().draw(&mut self.streams.fate);
            Arc::make_mut(level).fill_zone(i, tile);
            self.zones[i] = ZoneState::Observed(tile);
            let Vec2 { x, y } = area.center();
            events.push(GameEvent::ZoneObserved { x, y });
        }
    }
}

fn sees(hero: &Player, area: &Aabb) -> bool {
    let sight = match hero.character() {
        Character::Nico => NICO_SIGHT,
        Character::Lola => LOLA_SIGHT,
    };
    let Vec2 { x, y } = hero.center();
    let aside = (area.x - x).max(x - area.x - area.w).max(0.0);
    let down = ((area.y - y) * 0.5).max(y - area.y - area.h).max(0.0);
    aside.hypot(down) <= sight
}
