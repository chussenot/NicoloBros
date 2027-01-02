//! What opponents know of the way the party plays, and how they use it.
//!
//! A habit is what the party does under attack, as a share from 0 to 1. It fades: half a
//! dozen attacks met otherwise change what opponents expect. They know what they saw, and tell
//! each other: habits are noted at the end of a step, while an opponent in sight attacks, and a
//! choice is made from those of the step before, never from the keys being pressed.
//!
//! A habit only weighs a choice among moves that exist anyway. Whatever it says, every
//! move keeps a weight from [`MIN_WEIGHT`] to [`MAX_WEIGHT`]: nothing is certain, and
//! nothing is ruled out.

use super::chance::Table;
use super::TICK;

/// Seconds under attack for a habit to lose most (63 %) of its weight.
const MEMORY_SECS: f32 = 2.5;
pub const MIN_WEIGHT: u32 = 1;
pub const MAX_WEIGHT: u32 = 6;
/// What a habit at its strongest adds to a weight, and its opposite takes away.
const PULL: f32 = 3.0;

/// The party's habits under attack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Habits {
    /// In the air.
    pub air: f32,
    /// Dashing, as often as it can be done. No jelly minds: it is for the king to come.
    pub dash: f32,
    /// Close to an opponent rather than away.
    pub near: f32,
}

/// What an opponent sees of one hero on one step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Seen {
    pub air: bool,
    /// Dashing, or not ready to dash again.
    pub dash: bool,
    pub near: bool,
}

impl Habits {
    /// Of somebody nobody has seen: no opinion.
    pub const UNKNOWN: Habits = Habits {
        air: 0.5,
        dash: 0.5,
        near: 0.5,
    };

    /// One step under attack, as seen: of two heroes, the mean.
    pub(crate) fn note(&mut self, seen: &[Seen]) {
        if seen.is_empty() {
            return;
        }
        let toward = |habit: &mut f32, is: fn(&Seen) -> bool| {
            let now = seen.iter().filter(|hero| is(hero)).count() as f32 / seen.len() as f32;
            *habit += (now - *habit) * TICK / MEMORY_SECS;
        };
        toward(&mut self.air, |hero| hero.air);
        toward(&mut self.dash, |hero| hero.dash);
        toward(&mut self.near, |hero| hero.near);
    }
}

/// `base`, pulled up by a strong habit (1) and down by a weak one (0).
fn weigh(base: u32, habit: f32) -> u32 {
    let pulled = base as f32 + PULL * (habit - 0.5) * 2.0;
    pulled.clamp(MIN_WEIGHT as f32, MAX_WEIGHT as f32).round() as u32
}

/// How a jelly hops. All start with the same crouch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Hop {
    #[default]
    Pounce,
    /// Low and far: for who keeps away.
    Long,
    /// High and short: for who jumps over.
    High,
}

/// The hops of monster number `id`, in reading order of the map: an even number makes a
/// jelly eager, an odd one wary, for its whole life.
pub fn hops(id: u32, habits: &Habits) -> Table<Hop> {
    let (long, high) = if id % 2 == 0 { (3, 1) } else { (1, 3) };
    table(vec![
        (Hop::Pounce, 3),
        (Hop::Long, weigh(long, 1.0 - habits.near)),
        (Hop::High, weigh(high, habits.air)),
    ])
}

fn table<T: Copy>(moves: Vec<(T, u32)>) -> Table<T> {
    Table::new(moves).expect("weights are at least MIN_WEIGHT")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_habit_fades_and_stays_a_share() {
        let jumps = Seen {
            air: true,
            dash: false,
            near: false,
        };
        let mut habits = Habits::UNKNOWN;
        for _ in 0..120 * 15 {
            habits.note(&[jumps]);
        }
        assert!(habits.air > 0.99 && habits.air <= 1.0);
        assert!(habits.near < 0.01 && habits.near >= 0.0);
        let walks = Seen {
            air: false,
            ..jumps
        };
        for _ in 0..120 * 5 / 2 {
            habits.note(&[walks]);
        }
        assert!((0.3..0.45).contains(&habits.air), "{}", habits.air);
        let mut two = Habits::UNKNOWN;
        for _ in 0..120 * 15 {
            two.note(&[jumps, walks]);
        }
        assert!((two.air - 0.5).abs() < 0.01, "two heroes are a mean");
        habits.note(&[]);
    }

    #[test]
    fn every_weight_stays_within_its_bounds() {
        let steps = || (0..=10).map(|i| i as f32 / 10.0);
        for (air, dash, near) in
            steps().flat_map(|a| steps().flat_map(move |d| steps().map(move |n| (a, d, n))))
        {
            let habits = Habits { air, dash, near };
            let bounds = MIN_WEIGHT..=MAX_WEIGHT;
            for id in 0..2 {
                assert!(hops(id, &habits).weights().all(|w| bounds.contains(&w)));
            }
        }
    }

    #[test]
    fn jellies_have_a_character_of_their_own() {
        let weights = |id| hops(id, &Habits::UNKNOWN).weights().collect::<Vec<_>>();
        assert_eq!(weights(0), weights(2));
        assert_ne!(weights(0), weights(1));
    }
}
