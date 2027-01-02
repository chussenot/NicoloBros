# Status

At most 40 lines. Rewritten, not appended to.

- **Phase:** 3, the uncertain room (`openspec/changes/phase-3-uncertain-room`).
- **Last result:** zones can be anchored by a slam and shaken for coins. No level has one yet, and nothing draws them.
- **Next bead:** `nb-qq1.4`, draw zones, the fate lab, a seed for the real game.
- **Parked:** nothing.

| Gate | Result | Proof |
|---|---|---|
| 1 | passed | `src/game/tests/labs.rs`, `replay.rs`, `dash.rs`, `reach.rs` |
| 2 | passed | `src/game/tests/gates.rs` (the duo room needs both heroes), the bot on every level with each hero, `docs/research/search-cost.md` (suite: about 10 s, limit 5 min) |

## Starting a session with an empty Beads database

`bd bootstrap --yes`, then `bd import docs/program/beads.jsonl`. The remote has no
`refs/dolt/data`, so that file is the only durable copy.

## Where the code differs from PROGRAM.md, section 1

That list was measured at `7362e32`. Since `93ecb90` (pull request #5):

- 318 tests pass, not 287, in 6 s.
- The music follows the play (`src/mood.rs`, `src/audio/band.rs`) and the picture
  has a shader, lights and hit-stop (`src/render/stage.rs`, `lights.rs`,
  `feel.rs`). The simulation did not change.
