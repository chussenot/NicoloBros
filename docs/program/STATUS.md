# Status

At most 40 lines. Rewritten, not appended to.

- **Phase:** 8, not started: [PHASE8.md](PHASE8.md). Phases 1 to 7 are done: [REPORT.md](REPORT.md).
- **Last result:** gate 7 passed.
- **Next bead:** none yet. Stage 1 of phase 8 waits for the owner's `/goal`.
- **Parked:** nothing.

| Gate | Result | Proof |
|---|---|---|
| 1 | passed | `src/game/tests/labs.rs`, `replay.rs`, `dash.rs`, `reach.rs` |
| 2 | passed | `src/game/tests/gates.rs` (the duo room needs both heroes), the bot on every level with each hero, `docs/research/search-cost.md` (suite: about 10 s, limit 5 min) |
| 3 | passed | `src/game/tests/fate.rs`, `dice.rs`; `chance.rs` and `src/game/dice.rs` (100,000 and 50,000 draws against the odds shown); the bot crosses the fate lab without a bet, a shake or an anchor |
| 4 | passed | `src/game/tests/adaptive.rs`: plans and hops differ against opposite players, each rush after a whole wind-up, 3 hits and a daze, a bot who cannot know wins 12 of 12; `habits.rs`: weights within bounds |
| 5 | passed | `src/game/tests/run.rs`: 1,000 seeds sound for each of 3 parties, the bot finishes 54 runs, one run written out; 3,000 runs drawn in 0.26 s (release) |
| 6 | passed | `src/game/tests/nemesis.rs`: each trait from the falls, 20 falls at most, the bot beats every nemesis; `src/render/save.rs`: a save from before the program loads whole |
| 7 | passed | `src/game/tests/worlds.rs`: the campaign without `--fate` is as it was, and can be finished with it; `REPORT.md` |

## Starting a session with an empty Beads database

`bd bootstrap --yes`, then `bd import docs/program/beads.jsonl`. The remote has no
`refs/dolt/data`, so that file is the only durable copy.

## Where the code differs from PROGRAM.md, section 1

That list was measured at `7362e32`. Since `93ecb90` (pull request #5):

- 318 tests pass, not 287, in 6 s.
- The music follows the play (`src/mood.rs`, `src/audio/band.rs`) and the picture
  has a shader, lights and hit-stop (`src/render/stage.rs`, `lights.rs`,
  `feel.rs`). The simulation did not change.
