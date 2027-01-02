//! Dice, who loves company, and the three bets. A bet is a block: stand under it and jump
//! straight up. Whoever runs by and hits one has not bet. What is written on it is read from the
//! table that decides it, so neither the block nor Dice can lie.

use super::chance::{Stream, Table};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bet {
    Safe,
    Risk,
    /// Everything the party has, twice or not at all.
    Double,
}

/// Faster sideways than this is running by, px/s: half of a walk.
pub(crate) const RUNNING_BY: f32 = 100.0;

/// How a bet went, or did not yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BetState {
    #[default]
    Open,
    Won,
    Lost,
}

impl Bet {
    /// In the order of the blocks.
    pub const ALL: [Bet; 3] = [Bet::Safe, Bet::Risk, Bet::Double];

    /// What a party with `coins` pays to bet, and gets back when it wins. `None` when it
    /// has not enough.
    pub fn terms(self, coins: u32) -> Option<(u32, u32)> {
        let (stake, prize) = match self {
            Bet::Safe => (2, 3),
            Bet::Risk => (3, 10),
            Bet::Double => (coins.max(1), coins.saturating_mul(2)),
        };
        (coins >= stake).then_some((stake, prize))
    }

    fn table(self) -> Table<bool> {
        // Out of 100: the odds shown are exact.
        let (win, lose) = match self {
            Bet::Safe => (83, 17),
            Bet::Risk => (33, 67),
            Bet::Double => (1, 1),
        };
        Table::new(vec![(true, win), (false, lose)]).expect("good weights")
    }

    /// The odds of winning, in percent.
    pub fn odds(self) -> u32 {
        self.table().shares()[0].1
    }

    pub(crate) fn draw(self, stream: &mut Stream) -> bool {
        self.table().draw(stream)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::chance::Streams;

    #[test]
    fn many_bets_agree_with_the_odds_shown() {
        const BETS: u32 = 50_000;
        for bet in Bet::ALL {
            let mut stream = Streams::new(11).fate;
            let won = (0..BETS).filter(|_| bet.draw(&mut stream)).count() as f64;
            let p = f64::from(bet.odds()) / 100.0;
            let deviation = (f64::from(BETS) * p * (1.0 - p)).sqrt();
            let off = (won - f64::from(BETS) * p).abs();
            assert!(off <= 4.0 * deviation, "{bet:?}: {won}");
        }
    }

    #[test]
    fn terms_ask_for_what_the_party_has() {
        assert_eq!(Bet::Safe.terms(1), None);
        assert_eq!(Bet::Safe.terms(2), Some((2, 3)));
        assert_eq!(Bet::Risk.terms(2), None);
        assert_eq!(Bet::Double.terms(0), None);
        assert_eq!(Bet::Double.terms(7), Some((7, 14)));
    }
}
