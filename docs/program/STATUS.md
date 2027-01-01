# Status

At most 40 lines. Rewritten, not appended to.

- **Phase:** not started. Next is phase 0, discovery (documentation only).
- **Last result:** the program, CI and automatic merge are set up.
- **Next bead:** none exists yet. Phase 0 creates them.
- **Parked:** nothing.

## Where the code differs from PROGRAM.md, section 1

That list was measured at `7362e32`. Since `93ecb90` (pull request #5):

- 318 tests pass, not 287.
- The music follows the play (`src/mood.rs`, `src/audio/band.rs`) and the picture
  has a shader, lights and hit-stop (`src/render/stage.rs`, `lights.rs`,
  `feel.rs`). The simulation did not change.
