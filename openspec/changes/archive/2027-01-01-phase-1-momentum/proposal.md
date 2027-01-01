# Phase 1: momentum room

## Why

Speed is never the player's own today: the one technique that gives some takes it
back by rule. The first pillar needs techniques that feed each other, and a way
to prove that they stay deterministic.

## What Changes

- Inputs can be recorded and replayed, with a hash of the world at every tick.
- A movement lab outside the campaign, measured by a test.
- The dash ends with its speed, which then decays. **BREAKING** for
  `docs/characters.md`, which documents the opposite.
- Springs and moving platforms in the level format.
- A wall rebound for Lola, a bounce for Nico.

## Capabilities

### New Capabilities

- `replay`: recording inputs and comparing runs tick by tick.
- `momentum`: how speed above the top speed is gained, kept and lost.
- `movement-lab`: the room and the measurements that tuning relies on.
- `level-parts`: springs and moving platforms.
- `hero-techniques`: the rebound and the bounce.

### Modified Capabilities

None: nothing was specified before.

## Impact

`src/game/` (player, world, level, autopilot), a `labs/` folder, the command line,
sprites and sounds for the new parts. Campaign files do not change.
