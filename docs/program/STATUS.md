# Status

At most 40 lines. Rewritten, not appended to.

- **Phase:** 2, two heroes (`openspec/changes/phase-2-two-heroes`). Phases 0 and 1 are done.
- **Last result:** two players in the world, not reachable from the title yet.
- **Next bead:** `nb-2iz.9`, what a fall costs them and the distance rule; then
  `nb-2iz.8`, keys, title and camera; then `nb-2iz.7`, gate 2.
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
