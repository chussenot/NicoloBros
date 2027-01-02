//! Zones: places that are not decided yet. A hero near enough decides them, by
//! looking; what comes out is drawn from the zone's own table.

use std::sync::Arc;

use super::chance::Streams;
use super::character::Character;
use super::dice::{Bet, BetState};
use super::level::{Level, Tile, Zone, TILE};
use super::physics::{Aabb, Vec2};
use super::player::{Player, GRAVITY, GRAVITY_JUMP_HELD, MAX_FALL_SPEED};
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

/// What the first shake of a run costs, in coins; each one costs that much more.
pub const SHAKE_PRICE: u32 = 2;
/// A slam this near a zone anchors it, px: on it, or on the next tile.
const ANCHOR_REACH: f32 = 24.0;

/// What is known of a zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneState {
    /// Air so far, and anything of its table next.
    Unobserved,
    /// Drawn: its cells are this.
    Observed(Tile),
    /// This for the rest of the run.
    Anchored(Tile),
}

/// The chance in a world: its random numbers, and what they made of its zones.
#[derive(Clone, Debug, PartialEq)]
pub struct Fate {
    /// What it all comes from.
    pub(crate) seed: u64,
    pub(crate) streams: Streams,
    /// In the order of [`Level::zones`].
    pub(crate) zones: Vec<ZoneState>,
    /// Shakes paid for so far.
    shakes: u32,
    /// In the order of [`Bet::ALL`].
    bets: [BetState; 3],
}

impl Fate {
    pub(crate) fn new(level: &Level, seed: u64) -> Fate {
        Fate {
            seed,
            streams: Streams::new(seed),
            zones: vec![ZoneState::Unobserved; level.zones().len()],
            shakes: 0,
            bets: [BetState::Open; 3],
        }
    }

    /// The states of the level's zones, in the order of [`Level::zones`].
    pub fn zones(&self) -> &[ZoneState] {
        &self.zones
    }

    /// What the next shake costs.
    pub fn price(&self) -> u32 {
        SHAKE_PRICE * (self.shakes + 1)
    }

    /// How the bets went, in the order of [`Bet::ALL`].
    pub fn bets(&self) -> &[BetState; 3] {
        &self.bets
    }

    /// A hero's head met the block of bet `i`. Returns the party's coins after it. A bet
    /// that was made already is a block like any other.
    pub(crate) fn bet(
        &mut self,
        i: usize,
        coins: u32,
        at: Vec2,
        events: &mut Vec<GameEvent>,
    ) -> u32 {
        let Vec2 { x, y } = at;
        if self.bets[i] != BetState::Open {
            return coins;
        }
        let Some((stake, prize)) = Bet::ALL[i].terms(coins) else {
            events.push(GameEvent::BetRefused { x, y });
            return coins;
        };
        let won = Bet::ALL[i].draw(&mut self.streams.fate);
        let (state, coins, moved) = if won {
            (
                BetState::Won,
                (coins - stake).saturating_add(prize),
                prize - stake,
            )
        } else {
            (BetState::Lost, coins - stake, stake)
        };
        self.bets[i] = state;
        events.push(GameEvent::BetPlayed {
            x,
            y,
            won,
            coins: moved,
        });
        coins
    }

    /// A shake would change something: a zone is observed and not anchored.
    pub fn is_open(&self) -> bool {
        self.zones
            .iter()
            .any(|zone| matches!(zone, ZoneState::Observed(_)))
    }

    /// Whether a shake would do anything: `coins` pay for it, a zone is observed and not
    /// anchored, and none of these has any of the `bodies` in it.
    pub(crate) fn can_shake(
        &self,
        level: &Level,
        coins: u32,
        bodies: impl Iterator<Item = Aabb> + Clone,
    ) -> bool {
        let mut zones = level.zones().iter().zip(&self.zones);
        let taken = |(zone, state): (&Zone, &ZoneState)| {
            matches!(state, ZoneState::Observed(_)) && zone.holds(bodies.clone())
        };
        self.is_open() && coins >= self.price() && !zones.any(taken)
    }

    /// Draws every observed zone again that is not anchored. See [`Self::can_shake`].
    pub(crate) fn shake(&mut self, level: &mut Arc<Level>, events: &mut Vec<GameEvent>) {
        self.shakes += 1;
        events.push(GameEvent::Shaken);
        for i in 0..self.zones.len() {
            if matches!(self.zones[i], ZoneState::Observed(_)) {
                self.resolve(i, level, events);
            }
        }
    }

    /// Nico's slam landed: the observed zones beside him, or under him, are fixed.
    pub(crate) fn anchor(&mut self, level: &Level, nico: &Player, events: &mut Vec<GameEvent>) {
        for (zone, state) in level.zones().iter().zip(&mut self.zones) {
            let ZoneState::Observed(tile) = *state else {
                continue;
            };
            if zone.holds(std::iter::once(nico.aabb().grown(ANCHOR_REACH))) {
                *state = ZoneState::Anchored(tile);
                let Vec2 { x, y } = zone.area().center();
                events.push(GameEvent::ZoneAnchored { x, y });
            }
        }
    }

    fn resolve(&mut self, i: usize, level: &mut Arc<Level>, events: &mut Vec<GameEvent>) {
        let zone = &level.zones()[i];
        let Vec2 { x, y } = zone.area().center();
        let tile = zone.table().draw(&mut self.streams.fate);
        Arc::make_mut(level).fill_zone(i, tile);
        self.zones[i] = ZoneState::Observed(tile);
        events.push(GameEvent::ZoneObserved { x, y });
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
            self.resolve(i, level, events);
        }
    }
}

/// Everywhere the hero may be within half a second if they go on as they do, walking off
/// a ledge included: nothing is drawn there by a shake.
pub(crate) fn way_of(hero: &Player) -> Aabb {
    const AHEAD: f32 = 0.5;
    let Vec2 { x, y } = hero.velocity();
    let still = hero.on_ground() && x == 0.0;
    let fall = (y * AHEAD + 0.5 * GRAVITY * AHEAD * AHEAD).min(y.max(MAX_FALL_SPEED) * AHEAD);
    let down = if still { 0.0 } else { fall.max(0.0) };
    let up = y.min(0.0) * y / (2.0 * GRAVITY_JUMP_HELD);
    let (aside, body) = (x * AHEAD, hero.aabb());
    Aabb {
        x: body.x + aside.min(0.0),
        y: body.y + up,
        w: body.w + aside.abs(),
        h: body.h + down - up,
    }
}

/// How far a hero sees what is undecided, px.
pub fn sight(hero: Character) -> f32 {
    match hero {
        Character::Nico => NICO_SIGHT,
        Character::Lola => LOLA_SIGHT,
    }
}

fn sees(hero: &Player, area: &Aabb) -> bool {
    let Vec2 { x, y } = hero.center();
    let aside = (area.x - x).max(x - area.x - area.w).max(0.0);
    let down = ((area.y - y) * 0.5).max(y - area.y - area.h).max(0.0);
    (aside * aside + down * down).sqrt() <= sight(hero.character())
}
