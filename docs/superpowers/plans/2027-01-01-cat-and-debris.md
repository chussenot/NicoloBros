# Lola's Cat and Rapier Debris Implementation Plan

**Goal:** Give Lola a commandable black cat, and both characters physical debris.

**Architecture:** The cat is part of the deterministic simulation
(`src/game/familiar.rs`), reported through new `GameEvent`s. Rapier lives only in
`src/render/debris.rs`, fed by events and never read by the simulation.

**Tech stack:** Rust, macroquad 0.4, Sonomorph, rapier2d 0.36.1.

**Spec:** [the design](../specs/2027-01-01-cat-and-debris-design.md)

## Global constraints

- `rust-version = "1.90"`; `rapier2d` with `enhanced-determinism`.
- Reach 224 px; 5 coins per trip; cooldown 180 ticks; 100 points per kill.
- At most 96 debris pieces.

## Review focus

- V while Lola is dead, paused, or playing Nico: nothing happens.
- The target dies or is collected before the cat arrives: it comes back.
- Lola dies mid-errand: the cat is back at her side after the respawn.
- Lola runs off behind a wall during an errand: the cat still returns.
- Debris over pits: removed, never piling up out of sight.

## Task 1: the cat in the simulation

Files: create `src/game/familiar.rs`, `src/game/tests/familiar.rs`; modify
`src/events.rs`, `src/game/{mod,world,autopilot}.rs`.

Produces: `Input::familiar_pressed`; `World::familiar() -> Option<&Familiar>`;
`Familiar::{feet, center, facing, anim, is_ready, is_pouncing}`; `FamiliarAnim`;
`GameEvent::{CatSent, CatStruck, CatPuffed, CatIdle}`, each `{ x, y }`;
`world::CAT_SCORE`.

- [x] Tests for every rule in the spec and the first four review-focus lines; see them fail
- [x] Implement; all library tests pass, autopilot included
- [x] Commit

## Task 2: the cat on screen and in the speakers

Files: `src/render/{art,sprites,entities,input,particles,screens,cli}.rs`,
`src/audio/{cue,director,tests}.rs`, `audio/sfx/{meow,swipe}.abc`.

- [x] Tests: V reaches one step; cat kills show 100 and do not inflate the stomp popup; both cues audible and within budget
- [x] Implement, commit

## Task 3: Rapier debris

Files: create `src/render/debris.rs`; modify `Cargo.toml`, `src/render/{app,art,sprites,mod}.rs`.

Produces: `Debris::{new, reset(&Level), on_events(&[GameEvent], &World), shove(x, y, vx, vy), update(dt), pieces()}`.

- [x] Tests: pieces land on the ground and stay out of it; fall in pits and go; cap holds; lives end; shove moves near pieces only; scarf stays in one chain; same input gives same pieces; simulation unchanged
- [x] Implement, commit

## Task 4: docs and proof

- [x] README, `docs/characters.md`, `docs/audio.md`, screenshots
- [x] Full tests with and without audio, clippy, fmt; independent review
