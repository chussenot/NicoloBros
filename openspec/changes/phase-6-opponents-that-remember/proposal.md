# Phase 6: opponents that remember

## Why

A run should leave something behind other than a score. What beat you should know it.

## What changes

- Monsters have tempers where opponents learn: beetles and hedgehogs are hunters, guardians,
  collectors, gamblers or mimics. A mark over the head says which. Jellies keep being eager or wary.
- The bat queen and the king of spines choose between charging, feinting and holding, as the
  beetle king does.
- A nemesis: after three lives lost in fate runs, the boss of your next own run has a name, a
  crest, at most three traits and lines, all made from those falls. Beaten, it forgets them.
- Saves have a version. A save from a later game is left alone.
- The campaign does not change, nor do shared runs (the day's, or a given seed).

## Impact

- Code: `src/game/temper.rs`, `src/game/nemesis.rs`, `Boss`, `Run`, `Progress`, `src/render/save.rs`,
  `src/render/nemesis.rs`.
- Docs: `docs/worlds.md`, `docs/simulation.md`, `docs/characters.md` if heroes are touched.
