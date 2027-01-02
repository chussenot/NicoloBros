# Status

At most 40 lines. Rewritten, not appended to.

- **Phase:** 4, opponents that learn (`openspec/changes/phase-4-adaptive-boss`).
- **Last result:** gate 3 passed. Jellies learn habits in `--lab king`.
- **Next bead:** `nb-sdg.2`, the beetle king charges, feints or holds.
- **Parked:** nothing.

| Gate | Result | Proof |
|---|---|---|
| 1 | passed | `src/game/tests/labs.rs`, `replay.rs`, `dash.rs`, `reach.rs` |
| 2 | passed | `src/game/tests/gates.rs` (the duo room needs both heroes), the bot on every level with each hero, `docs/research/search-cost.md` (suite: about 10 s, limit 5 min) |
| 3 | passed | `src/game/tests/fate.rs`, `dice.rs`; `chance.rs` and `src/game/dice.rs` (100,000 and 50,000 draws against the odds shown); the bot crosses the fate lab without a bet, a shake or an anchor |

## Starting a session with an empty Beads database

`bd bootstrap --yes`, then `bd import docs/program/beads.jsonl`. The remote has no
`refs/dolt/data`, so that file is the only durable copy.

## Where the code differs from PROGRAM.md, section 1

That list was measured at `7362e32`. Since `93ecb90` (pull request #5):

- 318 tests pass, not 287, in 6 s.
- The music follows the play (`src/mood.rs`, `src/audio/band.rs`) and the picture
  has a shader, lights and hit-stop (`src/render/stage.rs`, `lights.rs`,
  `feel.rs`). The simulation did not change.
