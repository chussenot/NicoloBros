# Phase 3: the uncertain room

## Why

Nothing in the game is uncertain: once learned, a room plays the same for ever. The
third pillar needs chance the player can read, influence and refuse, and one room that
tells whether this is fun before anything is built on it.

## What Changes

- A run has a seed and four independent streams of random numbers.
- Zones of a level: a table of outcomes with weights, drawn when a hero comes near.
- Lola sees further, so she chooses when to look. Nico's slam anchors a zone for good.
- A shake, paid in coins, draws every observed zone again unless it is anchored.
- Dice, and three bets made by jumping into a block: Safe, Risk, Double or Nothing.
- The `fate` lab: three zones, Dice, and a route that needs none of it.

The campaign has no zone and no Dice: it plays exactly as before.

## Capabilities

### New Capabilities

- `chance`: the seed, the streams, and what is drawn from them.
- `fate-zones`: tables, the three states, looking, anchoring and shaking.
- `dice`: the character and the bets.

### Modified Capabilities

None.

## Impact

`src/game/` (level format, world, replay), one key (R), the HUD, sprites for the three
states and for Dice, `docs/worlds.md`, `docs/simulation.md`. `World` grows by the streams
and the zones, which the bot's search copies: the gate measures it.
