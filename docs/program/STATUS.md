# Status

At most 40 lines. Rewritten, not appended to.

- **Phase:** 5, fate runs (`openspec/changes/phase-5-fate-run`).
- **Last result:** gate 4 passed.
- **Next bead:** `nb-7ca.2`, a whole run drawn from a seed.
- **Parked:** nothing.

| Gate | Result | Proof |
|---|---|---|
| 1 | passed | `src/game/tests/labs.rs`, `replay.rs`, `dash.rs`, `reach.rs` |
| 2 | passed | `src/game/tests/gates.rs` (the duo room needs both heroes), the bot on every level with each hero, `docs/research/search-cost.md` (suite: about 10 s, limit 5 min) |
| 3 | passed | `src/game/tests/fate.rs`, `dice.rs`; `chance.rs` and `src/game/dice.rs` (100,000 and 50,000 draws against the odds shown); the bot crosses the fate lab without a bet, a shake or an anchor |
| 4 | passed | `src/game/tests/adaptive.rs`: plans and hops differ against opposite players, each rush after a whole wind-up, 3 hits and a daze, a bot who cannot know wins 12 of 12; `habits.rs`: weights within bounds |

## Starting a session with an empty Beads database

`bd bootstrap --yes`, then `bd import docs/program/beads.jsonl`. The remote has no
`refs/dolt/data`, so that file is the only durable copy.

## Where the code differs from PROGRAM.md, section 1

That list was measured at `7362e32`. Since `93ecb90` (pull request #5):

- 318 tests pass, not 287, in 6 s.
- The music follows the play (`src/mood.rs`, `src/audio/band.rs`) and the picture
  has a shader, lights and hit-stop (`src/render/stage.rs`, `lights.rs`,
  `feel.rs`). The simulation did not change.
