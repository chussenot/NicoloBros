//! Chance: a run's random numbers, and tables of weighted outcomes.
//!
//! Everything drawn comes from the run's seed, and from nowhere else: the same seed
//! and the same inputs give the same run. Each use has its own stream, so that one
//! more draw for a monster does not change what fate has in store.
//!
//! The screen shows [`Table::shares`] and the simulation calls [`Table::draw`]: the
//! odds announced are those of the draw because they are read from the same table.

/// One stream of random numbers: SplitMix64. Small, fast, and even enough for a
/// game; not for secrets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stream(u64);

impl Stream {
    const STEP: u64 = 0x9e37_79b9_7f4a_7c15;

    pub fn new(seed: u64) -> Stream {
        Stream(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(Self::STEP);
        let z = self.0;
        let z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number under `n`, each as likely as the others. `n` must not be 0.
    pub fn below(&mut self, n: u32) -> u32 {
        assert!(n > 0, "nothing to draw from");
        // The high half of a 128-bit product: off by less than one draw in 2^32.
        ((u128::from(self.next()) * u128::from(n)) >> 64) as u32
    }
}

/// The streams of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Streams {
    /// Which rooms a run goes through.
    pub world: Stream,
    /// Who is in them.
    pub encounter: Stream,
    /// What opponents choose.
    pub enemy: Stream,
    /// Zones and bets.
    pub fate: Stream,
}

impl Streams {
    pub fn new(seed: u64) -> Streams {
        // Each starts from a number of a stream made for that: neighbouring seeds,
        // and the streams of one seed, have nothing in common.
        let mut seeds = Stream::new(seed);
        let mut stream = || Stream::new(seeds.next());
        Streams {
            world: stream(),
            encounter: stream(),
            enemy: stream(),
            fate: stream(),
        }
    }
}

/// The most one outcome may weigh.
pub const MAX_WEIGHT: u32 = 1000;

/// Outcomes and their weights.
#[derive(Clone, Debug, PartialEq)]
pub struct Table<T> {
    outcomes: Vec<(T, u32)>,
}

impl<T: Copy> Table<T> {
    /// `None` without an outcome, with a weight that is not in 1..=[`MAX_WEIGHT`], or with
    /// an outcome under one percent: it would be shown as 0 and happen all the same.
    pub fn new(outcomes: Vec<(T, u32)>) -> Option<Table<T>> {
        let weighs = |(_, weight): &(T, u32)| (1..=MAX_WEIGHT).contains(weight);
        if outcomes.is_empty() || !outcomes.iter().all(weighs) {
            return None;
        }
        let table = Table { outcomes };
        let total = table.total();
        let shows = |(_, weight): &(T, u32)| weight * 100 >= total;
        table.outcomes.iter().all(shows).then_some(table)
    }

    fn total(&self) -> u32 {
        self.outcomes.iter().map(|(_, weight)| weight).sum()
    }

    pub fn weights(&self) -> impl Iterator<Item = u32> + '_ {
        self.outcomes.iter().map(|(_, weight)| *weight)
    }

    /// The outcome named first.
    pub fn first(&self) -> T {
        self.outcomes[0].0
    }

    pub fn draw(&self, stream: &mut Stream) -> T {
        let mut left = stream.below(self.total());
        for &(outcome, weight) in &self.outcomes {
            if left < weight {
                return outcome;
            }
            left -= weight;
        }
        unreachable!("the number drawn is under the total")
    }

    /// Each outcome with its odds in percent, rounded so that they add up to 100.
    pub fn shares(&self) -> Vec<(T, u32)> {
        let total = self.total();
        let mut shares: Vec<(T, u32)> = self
            .outcomes
            .iter()
            .map(|&(outcome, weight)| (outcome, weight * 100 / total))
            .collect();
        let missing = 100 - shares.iter().map(|(_, share)| share).sum::<u32>();
        // To those the rounding down took the most from.
        let mut by_loss: Vec<usize> = (0..shares.len()).collect();
        by_loss.sort_by_key(|&i| std::cmp::Reverse(self.outcomes[i].1 * 100 % total));
        for &i in by_loss.iter().take(missing as usize) {
            shares[i].1 += 1;
        }
        shares
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_numbers_are_the_published_ones() {
        // SplitMix64 from 0, as in its reference implementation.
        let mut stream = Stream::new(0);
        assert_eq!(stream.next(), 0xe220_a839_7b1d_cdaf);
        assert_eq!(stream.next(), 0x6e78_9e6a_a1b9_65f4);
        assert_eq!(stream.next(), 0x06c4_5d18_8009_454f);
    }

    #[test]
    fn a_stream_leaves_the_others_alone() {
        type Pick = fn(&mut Streams) -> &mut Stream;
        let picks: [Pick; 4] = [
            |s| &mut s.world,
            |s| &mut s.encounter,
            |s| &mut s.enemy,
            |s| &mut s.fate,
        ];
        let fresh = Streams::new(7);
        for (used, pick) in picks.iter().enumerate() {
            let mut streams = fresh;
            for _ in 0..1000 {
                pick(&mut streams).below(6);
            }
            for (other, look) in picks.iter().enumerate() {
                let same = *look(&mut streams) == *look(&mut fresh.clone());
                assert_eq!(same, other != used, "{used} {other}");
            }
        }
        // And no two are the same numbers.
        let mut firsts: Vec<u64> = picks.iter().map(|p| p(&mut fresh.clone()).next()).collect();
        firsts.extend(picks.iter().map(|p| p(&mut Streams::new(8)).next()));
        firsts.sort_unstable();
        firsts.dedup();
        assert_eq!(firsts.len(), 8);
    }

    #[test]
    fn many_draws_agree_with_the_weights() {
        const DRAWS: u32 = 100_000;
        for weights in [vec![1], vec![3, 2, 1], vec![1, 99], vec![5, 5, 5, 5, 5, 5]] {
            let outcomes: Vec<(usize, u32)> = weights.iter().copied().enumerate().collect();
            let table = Table::new(outcomes).unwrap();
            let mut stream = Streams::new(2027).fate;
            let mut counts = vec![0u32; weights.len()];
            for _ in 0..DRAWS {
                counts[table.draw(&mut stream)] += 1;
            }
            let total: u32 = weights.iter().sum();
            for (count, weight) in counts.iter().zip(&weights) {
                let p = f64::from(*weight) / f64::from(total);
                let expected = f64::from(DRAWS) * p;
                let deviation = (expected * (1.0 - p)).sqrt();
                let off = (f64::from(*count) - expected).abs();
                assert!(off <= 4.0 * deviation, "{weights:?}: {counts:?}");
            }
        }
    }

    #[test]
    fn shares_add_up_to_a_hundred_and_stay_within_one_of_the_odds() {
        for weights in [
            vec![1, 1, 1],
            vec![3, 2, 1],
            vec![10, 990],
            vec![1; 7],
            vec![4],
        ] {
            let total: u32 = weights.iter().sum();
            let table = Table::new(weights.iter().map(|w| (*w, *w)).collect()).unwrap();
            let shares = table.shares();
            assert_eq!(shares.iter().map(|(_, s)| s).sum::<u32>(), 100);
            for (weight, share) in shares {
                let exact = f64::from(weight * 100) / f64::from(total);
                assert!((f64::from(share) - exact).abs() < 1.0, "{weights:?}");
                assert!(share > 0, "{weights:?}: what can happen is shown");
            }
        }
    }

    #[test]
    fn a_table_needs_outcomes_and_weights() {
        assert!(Table::<u8>::new(vec![]).is_none());
        assert!(Table::new(vec![(1, 1), (2, 0)]).is_none());
        assert!(Table::new(vec![(1, MAX_WEIGHT + 1)]).is_none());
        assert!(Table::new(vec![(1, 1), (2, 99)]).is_some());
        assert!(Table::new(vec![(1, 1), (2, 100)]).is_none(), "under 1 %");
    }
}
