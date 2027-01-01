# Lola's cat and Rapier debris: design

Status: approved.

## Intent

Make Lola a real alternative to Nico, and make hits feel physical. Use
[Rapier](https://github.com/dimforge/rapier) where it shows and cannot hurt.

**Non-goals:** moving the player or enemies with Rapier, new bonus types, new
levels. **Anti-goal:** any effect that changes a run's outcome.

## Approaches

| Approach | Trade-off | |
|---|---|---|
| Rapier for debris only, in the frontend | Spectacle for free; the simulation stays deterministic and hand-tuned | **chosen** |
| Rapier for all movement | One physics engine, but every jump is retuned, tile seams catch, and the replay and completion tests lose their footing | rejected |
| Extend the existing particles by hand | No dependency, but no rotation, stacking or joints | rejected |

One context-sensitive button was chosen over separate attack and fetch buttons.

## The cat (Lola only, simulation)

- Follows by replaying Lola's own path a few steps late, so it runs and jumps
  where she did and cannot get stuck. Sits when she stops, beside her.
- **V** sends it up to 7 tiles (224 px), never through solid tiles. Nearest
  enemy ahead of Lola first; with none, up to 5 nearby coins. Nothing in
  reach: a "?" and no cooldown.
- Then it returns. If the way back is blocked or takes too long it vanishes
  and reappears by Lola in a puff of smoke.
- Cooldown 1.5 s from its return. Eyes glow when it is ready.
- A kill is a flat 100 points and leaves the stomp chain alone. Coins count as
  usual. It cannot be hurt and never triggers checkpoints or the goal.

## Debris (both characters, frontend)

- Beaten enemies break up: beetle into shell, head and legs; jelly into bouncy
  blobs and its spring. Coins throw small bits. A lost life drops the scarf,
  a jointed chain, in the character's colours.
- Lola's dash and the cat's pounce shove nearby debris.
- At most 96 pieces, the oldest give way; each fades out. Stops while paused.

## Constraints

- `rapier2d` 0.36.1 raises the minimum Rust from 1.85 to 1.90.
- `src/game` gains no dependency, clock or randomness.
