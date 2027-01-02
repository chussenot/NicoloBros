# Phase 4: opponents that learn

## Why

An opponent always does the same thing, so the second fight is the first one again. An
opponent that expects what you usually do asks you to change your ways, which is a better
reason to play well than more health or more speed.

## What Changes

- The world keeps a few habits of the party: shares of the recent past that fade.
- A jelly chooses among three hops, the beetle king among three plans, with weights that the
  habits pull and that stay within bounds.
- Each jelly is eager or wary for its whole life.
- `adaptive` in `world.toml`, off in the campaign; the `king` lab has it on.

No attack is new, and none is announced for less time. The campaign plays exactly as before.

## Capabilities

### New Capabilities

- `habits`: what is noted of the party, when, and how it fades.
- `adaptive-opponents`: how opponents choose, and what they may never do.

### Modified Capabilities

None.

## Impact

`src/game/habits.rs`, `enemy.rs`, `boss.rs`, `world.rs`, the `enemy` stream of chance, one rule in
`world.toml`. `World` grows by three numbers, which the bot's search copies.
