# Worlds, overworld map, bosses and secret exits

**Why.** One built-in level, no save: nothing to progress through, and no easy
way to add content. Adding a world must mean adding a folder, not code.

**Goals.** 3 worlds of 4 levels; a walkable map; progress saved; a boss per
world; a secret exit per world; music per world; every shipped level proved
finishable by a test. **Non-goals.** A visual editor, coin shop, power-ups.
**Anti-goal.** A level that compiles but cannot be finished.

## Approaches

1. **`world.toml` + ASCII maps (chosen).** Extends the existing format;
   readable diffs; written by hand or by an agent.
2. LDtk / Tiled. Mouse editing, but large JSON, one more tool, and a
   conversion of the existing level.
3. Rust tables. No parsing, but every tweak is a code change.

The map-points-to-level-files idea is SuperTux's (`worldmap.stwm`). No SuperTux
content is used: it is GPL / CC-BY-SA, this repository is MIT.

## Decisions

- **Files.** `worlds/<n>-<name>/{world.toml,map.txt,1.txt,2.txt,3.txt,star.txt}`.
  `build.rs` embeds every folder it finds. The connections between levels are
  the paths *drawn* in `map.txt`, so they are stated once.
- **World shape.** 1, 2, 3 (ends with the boss), and ★, reached from a secret
  exit. ★ gives one life the first time and opens a shortcut to the next world.
- **Secret exit.** A second goal flag `S`, behind a false wall `%` (drawn solid,
  passable, fades when entered).
- **Rules per level** (`world.toml`): `time`, `enemy_speed`. Which monsters, and
  where, is the level's map.
- **New.** Ice `i`; bat `b` (flies in waves); hedgehog `s` (cannot be stomped,
  the cat can take it).
- **Bosses.** 3 hits each, one pattern each, always telegraphed. Beetle king:
  charges, dazed by the arena's edge. Bat queen: swoops, then rests on the
  ground. Hedgehog king: rolls, and can be stomped only while dazed. The goal
  is locked until the boss is down. The cat does not attack bosses: the fight
  stays the player's.
- **Session.** Lives, score and coins carry over between levels. Game over
  returns to the map with 3 lives and no score; opened levels stay open.
- **Save.** TOML in the user's data directory, written atomically. An
  unreadable save is set aside, not overwritten. Headless runs never touch it.
- **The bot** becomes a planner that simulates a second or two ahead, so it can
  handle any level. A separate static check keeps human margins (walking
  speed, early take-offs).

## Builder's calls

Art, level layouts, tuning numbers, tunes, map look.
