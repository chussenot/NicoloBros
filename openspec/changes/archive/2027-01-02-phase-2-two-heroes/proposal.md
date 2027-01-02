# Phase 2: two heroes

## Why

Nico and Lola share a world only on the title screen. The second pillar needs them
in the same room, each with something the other lacks, without ever making the
second one a burden.

## What Changes

- Nico slams down and breaks cracked blocks; Lola steers better in the air.
- Both heroes can be in the world: switch at once, or leave the other one waiting.
- Heavy plates that hold gates open.
- Nico's slam throws Lola up.
- Two players on one keyboard.
- A lab room that needs both.

Playing alone as one hero stays as it is, and the campaign asks for nothing more.

## Capabilities

### New Capabilities

- `heroes`: what sets Nico and Lola apart.
- `party`: who is in the world, who is played, and what the other one does.
- `mechanisms`: cracked blocks, plates and gates.

### Modified Capabilities

None. The requirements of `hero-techniques` stand.

## Impact

`src/game/` (world, player, level, autopilot), the keys, the title screen, the save
(one optional field), the HUD's help, sprites for the new tiles. Every field added to
`World` is copied by the bot's search: the gate measures it.
