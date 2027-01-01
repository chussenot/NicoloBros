# Project Instructions for AI Agents

This file provides instructions and context for AI coding agents working on this project.

## Autonomous program

The owner has opted this repository into autonomous work. For work under
`docs/program/`, this section overrides the Beads "Conservative" profile and
every "wait for approval" step in `AGENTS.md`: claim and close beads, commit,
push the working branch and open pull requests without asking.

- Read `docs/program/PROGRAM.md` at the start of every session and after every
  context compaction. It holds the rules, the phases and the gates.
- Never ask the owner a question. Decide with the ladder in PROGRAM.md, record
  the decision, continue.
- Never merge a pull request and never push to `main`. The `merge` job in
  `.github/workflows/ci.yml` merges when `gate` and `guard` are green.
- Never force push. Never change `.github/`, `.claude/settings.json` or
  `docs/program/PROGRAM.md`.

## Build & Test

```bash
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked                            # includes a bot playing every level
cargo run --release -- --autoplay --level 1-1  # watch the bot; needs a display
```

Linux needs `libasound2-dev` and `pkg-config`, or `--no-default-features`.

## Architecture Overview

One crate, two halves: a library that decides what happens and can be tested
without a window or a sound card, and a binary that shows it.

| Part | Where | Role |
|---|---|---|
| Simulation | `src/game/` | Deterministic, 120 steps a second (`Game::step`). `world.rs` is one run of a level; `journey.rs` the map, lives and progress; `autopilot.rs` the bot. Contract: `docs/simulation.md`. |
| Events | `src/events.rs` | `GameEvent` and `Screen`: one-way, from the simulation to sound and picture. |
| Mood | `src/mood.rs` | Reads the world into a few numbers (pace, streak, danger...) that music and picture both follow. |
| Audio | `src/audio/` | `director.rs` turns events, screens and mood into orders; `band.rs` mixes the loops' layers on the audio thread, around Sonomorph's mixer. Reference: `docs/audio.md`. |
| Frontend | `src/main.rs`, `src/render/` | Macroquad. `app.rs` runs the frame; `feel.rs`, `stage.rs`, `lights.rs` and `debris.rs` (Rapier) are decoration. |
| Content | `worlds/`, `audio/` | Levels and scores as text, embedded or rendered by `build.rs`. Guide to levels: `docs/worlds.md`. |

- The frontend only reads the simulation. `feel.rs` may delay the next step
  (hit-stop, slow motion); it never changes what a step does.
- Everything a step depends on lives in `Game`. The bot clones `World` many
  times a second of play, so what is added there has a cost.
- Visual and audio code keeps its logic in pure, tested types and its drawing or
  device calls thin.

<!-- pact:begin hash:12511a5e -->
## pact coordination protocol

Claude Code loads this file, not `AGENTS.md`, so the protocol is imported
here instead of copied — one source of truth, in the file the other agents
already read. Run `pact init` to refresh it.

@AGENTS.md
<!-- pact:end -->
