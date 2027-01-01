# Movement lab

`labs/momentum.txt`, outside the campaign. Start it with
`cargo run --release -- --lab momentum`. No pit there kills: a miss costs time.

## Measures

`techniques_measure_what_the_document_says` in `src/game/tests/labs.rs` measures
these after a second's run-up on a flat floor, and fails when one leaves its range:

    cargo test --locked techniques_measure -- --nocapture

- **Flight:** the longest stretch in the air, along the ground.
- **Rise:** the highest point of the feet above the floor.
- **After 0.1 s:** the speed 12 ticks after the last tick at top speed.
- **Back to a run:** ticks until the speed is `RUN_SPEED` again.

### Before tuning (the game as the program found it)

| Technique | Flight | Rise | Top speed | After 0.1 s | Back to a run |
|---|---|---|---|---|---|
| Running jump | 223 px (7.0 tiles) | 143 px | 330 px/s | 330 px/s | 0 ticks |
| Dash | 0 | 0 | 480 px/s | 330 px/s | 1 tick |
| Jump out of a dash | 223 px (7.0 tiles) | 143 px | 480 px/s | 330 px/s | 1 tick |

The last two rows are the problem in one line: jumping out of a dash goes exactly
as far as jumping without one.
