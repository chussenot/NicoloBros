# Status

At most 40 lines. Rewritten, not appended to.

- **Phase:** 1, momentum room (`openspec/changes/phase-1-momentum`). Phase 0 is done.
- **Last result:** movement lab (`--lab momentum`) and its baseline.
- **Next bead:** `nb-cf8.3`, the dash keeps its speed.
- **Parked:** nothing.

## Starting a session with an empty Beads database

`bd bootstrap --yes`, then `bd import docs/program/beads.jsonl`. The remote has no
`refs/dolt/data`, so that file is the only durable copy.

## Where the code differs from PROGRAM.md, section 1

That list was measured at `7362e32`. Since `93ecb90` (pull request #5):

- 318 tests pass, not 287, in 6 s.
- The music follows the play (`src/mood.rs`, `src/audio/band.rs`) and the picture
  has a shader, lights and hit-stop (`src/render/stage.rs`, `lights.rs`,
  `feel.rs`). The simulation did not change.
