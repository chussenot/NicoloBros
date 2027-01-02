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

### With the dash keeping its speed (GD-026)

| Technique | Covered | Flight | Rise | Top speed | After 0.1 s | Slowest | Back to a run |
|---|---|---|---|---|---|---|---|
| Running jump | 226 px | 223 px (7.0 tiles) | 143 px | 330 px/s | 330 px/s | 330 px/s | 0 ticks |
| Dash | 96 px | 0 | 0 | 480 px/s | 410 px/s | 330 px/s | 26 ticks |
| Jump out of a dash | 364 px | 265 px (8.3 tiles) | 143 px | 480 px/s | 451 px/s | 330 px/s | 71 ticks |
| Spring | 319 px | 256 px (8.0 tiles) | 216 px | 330 px/s | 330 px/s | 330 px/s | 0 ticks |
| Dash into a wall, rebound | 119 px | 158 px | 219 px | 480 px/s | 455 px/s | 330 px/s | 72 ticks |
| Bounce (Nico) | 487 px | 258 px (8.1 tiles) | 189 px | 330 px/s | 330 px/s | 330 px/s | 0 ticks |

The rebound ends left of where it began to turn round, so its ground covered is small;
what it gives is height and the speed back. The bounce's ground covered counts the jump before it.

The decay is the existing `OVERSPEED_DECEL` on the ground: 26 ticks, about twice the
jump buffer, so there is time to use the speed but not to coast on it. In the air it
is `AIR_DECEL`, or letting go of the direction would have been the faster way to fly.

## Springs

A spring throws at 1150 px/s whatever the player does: 7 tiles up, against 4.5 for a
held running jump. That opens a height no jump reaches, and a flight of about 8 tiles
at a run. The room has a ledge 6 tiles high with two springs before it.

## Moving platforms

120 px/s, over half a walk: slow enough to board at a walk, fast enough that a jump
taken with one goes further than from the ground. Position is a whole number of pixels per tick and
a function of the clock alone, so a platform never drifts and costs the bot nothing to copy.
