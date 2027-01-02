# Phase 7: integration and report

## Why

Fate and opponents who learn live in labs and fate runs. The campaign should be able to have them,
without anybody finding it changed before its owner has judged them.

## What changes

- `world.toml` switches fate and learning opponents level by level: off, an option, or on. Five
  levels of worlds 2 and 3 have them as an option, which `--fate` turns on. Without it the campaign is
  the one it was.
- Odds are never drawn under the bar at the top.
- Sound: tension near an undecided zone, which resolves when it is decided; a motif for the nemesis;
  two notes for each move of a chain.
- `docs/program/REPORT.md`.

## Impact

- Code: `campaign.rs`, `level.rs`, `mood.rs`, `audio/`, `render/fate.rs`, `render/cli.rs`.
- Content: levels 2-1, 2-2, 3-1, 3-2, 3-3.
- Docs: `docs/worlds.md`, `docs/audio.md`, `README.md`.
