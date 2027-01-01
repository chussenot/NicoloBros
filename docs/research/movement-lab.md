# Movement lab

`labs/momentum.txt`, outside the campaign. Start it with
`cargo run --release -- --lab momentum`. No pit there kills: a miss costs time.

## Measures

`techniques_measure_what_the_document_says` in `src/game/tests/labs.rs` measures
these after a second's run-up on a flat floor, and fails when one leaves its range:

    cargo test --locked techniques_measure -- --nocapture

- **Covered:** the ground covered from the technique's start until the hero stands
  again, dash over.
- **Flight:** the longest stretch in the air, along the ground.
- **Rise:** the highest point of the feet above the floor.
- **After 0.1 s:** the speed 12 ticks after the last tick at top speed (after the
  take-off for a running jump, which adds no speed).
- **Slowest:** the lowest speed from there to the end of the three seconds.
- **Back to a run:** ticks from the top speed until it is `RUN_SPEED` again.

### Before tuning (the game as the program found it)

| Technique | Covered | Flight | Rise | Top speed | After 0.1 s | Slowest | Back to a run |
|---|---|---|---|---|---|---|---|
| Running jump | 226 px | 223 px (7.0 tiles) | 143 px | 330 px/s | 330 px/s | 330 px/s | 0 ticks |
| Dash | 96 px | 0 | 0 | 480 px/s | 330 px/s | 330 px/s | 1 tick |
| Jump out of a dash | 322 px | 223 px (7.0 tiles) | 143 px | 480 px/s | 330 px/s | 330 px/s | 1 tick |

The last two rows are the problem in one line: jumping out of a dash goes exactly
as far, once in the air, as jumping without one.
