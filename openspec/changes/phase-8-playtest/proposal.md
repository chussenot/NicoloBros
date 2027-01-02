# Phase 8, stage 1: a session worth recording

## Why

Nobody has played the game. Fifteen minutes of somebody playing are worth recording whole: what they did
answers more than what they can be asked, and a later change cannot be judged without it.

## What changes

- `--playtest NAME` records a session: how each launch starts, every input, frame times. It replays to the same
  hashes, on any machine.
- G and B mark a moment as good or bad. The terminal asks the session's questions after it.
- `--report FILE` turns a session into text; `--clip FILE` shows any moment of it again.
- `scripts/playtest.sh N` runs session N of `PHASE8.md` and sends it.
- The simulation stops using the system's sine, which is not the same on every system.

## Impact

- Code: `src/playtest/` (new, library), `src/render/app.rs`, `cli.rs`, `main.rs`, `src/game/mod.rs`.
- Nothing changes for somebody who plays without `--playtest`.
