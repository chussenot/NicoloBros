//! Recording a run and playing it again.
//!
//! A run is a function of where it starts and of its inputs, one per
//! [`super::TICK`]. A [`Recording`] holds just that; [`Recording::hashes`]
//! plays it and returns [`World::state_hash`] after every tick, and
//! [`first_difference`] names the tick where two runs part. Comparing every
//! tick, not only the end, is what makes a lost determinism easy to find.

use std::sync::Arc;

use super::habits::Habits;
use super::level::Level;
use super::party::Party;
use super::world::{Carry, World};
use super::Input;
use crate::events::GameEvent;

/// Where a run starts, and what was pressed.
#[derive(Clone, Debug, PartialEq)]
pub struct Recording {
    pub level: Arc<Level>,
    pub party: Party,
    pub carry: Carry,
    /// What chance has in store.
    pub seed: u64,
    /// What opponents know of the party already.
    pub habits: Habits,
    pub inputs: Vec<Input>,
}

impl Recording {
    /// Nothing pressed yet, at the start of `level`.
    pub fn new(level: Arc<Level>, party: impl Into<Party>, carry: Carry) -> Recording {
        Recording {
            level,
            party: party.into(),
            carry,
            seed: 0,
            habits: Habits::UNKNOWN,
            inputs: Vec::new(),
        }
    }

    /// Plays a run from the start, asking `player` for each input, until it
    /// answers `None` or `limit` ticks have passed. Returns the last world.
    pub fn record(
        &mut self,
        limit: usize,
        mut player: impl FnMut(&World) -> Option<Input>,
    ) -> World {
        self.inputs.clear();
        let mut world = self.start();
        let mut events = Vec::new();
        while self.inputs.len() < limit {
            let Some(input) = player(&world) else { break };
            self.inputs.push(input);
            world.step(&input, &mut events);
            events.clear();
        }
        world
    }

    /// The world before the first input.
    pub fn start(&self) -> World {
        World::enter(Arc::clone(&self.level), self.party, self.carry)
            .with_seed(self.seed)
            .with_habits(self.habits)
    }

    /// Plays the run again, showing `see` each world and the events of its
    /// tick.
    pub fn replay(&self, mut see: impl FnMut(&World, &[GameEvent])) {
        let mut world = self.start();
        let mut events = Vec::new();
        for input in &self.inputs {
            world.step(input, &mut events);
            see(&world, &events);
            events.clear();
        }
    }

    /// The hash of the world after every tick.
    pub fn hashes(&self) -> Vec<u64> {
        let mut hashes = Vec::with_capacity(self.inputs.len());
        self.replay(|world, _| hashes.push(world.state_hash()));
        hashes
    }
}

/// The first tick (from 0) where two runs differ, a run that stops early
/// included; `None` when they are the same.
pub fn first_difference(a: &[u64], b: &[u64]) -> Option<usize> {
    let shared = a.len().min(b.len());
    (0..shared)
        .find(|&i| a[i] != b[i])
        .or((a.len() != b.len()).then_some(shared))
}

/// FNV-1a over whatever is written to it. Written to with `{:?}`, which
/// prints every field of a value and the shortest text that gives a float
/// back, it tells apart any two states that play differently.
pub(crate) struct Hasher(u64);

impl Hasher {
    pub(crate) fn new() -> Hasher {
        Hasher(0xcbf2_9ce4_8422_2325)
    }

    pub(crate) fn finish(self) -> u64 {
        self.0
    }
}

impl std::fmt::Write for Hasher {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        for byte in s.bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
        Ok(())
    }
}
