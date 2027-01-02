# Phase 5: the fate run

## Why

Zones, bets and opponents that learn each work in a room of their own. A run puts them one after the
other, in an order nobody knows before, with something at stake: the lives you started with.

## What changes

- 20 rooms written by hand in `rooms/`, in the format of levels, under a few lines that say what
  each is for. Slots for opponents, traps and rewards are filled by seed.
- A run: 10 stages drawn from a seed before the first step, with at least one fork where signs say
  what waits behind each exit.
- From the title: `R` starts a run, `T` the run of the day. `--run`, `--daily` and `--seed N`.
- A summary with the seed, and an archive of runs in the save. Nothing in it makes a run easier.
- The campaign does not change.

## Impact

- Code: `src/game/run.rs`, `Game`, `Progress`, `src/render/signs.rs`, title and summary screens.
- Docs: `docs/worlds.md` (rooms), `docs/simulation.md` (runs), README.
