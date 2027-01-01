# Current state

What the program starts from, measured on `main` at `406d2ab` (2027-01-01).
The next document is the [design](../design/gdd.md).

## Architecture

| Layer | Files | What matters to this program |
|---|---|---|
| Game and screens | `src/game/mod.rs` | `Game::step(&Input)`; `Mode::Single` or `Mode::Campaign`. A third mode fits here. |
| One run of a level | `src/game/world.rs` | `World` is a plain value: `Clone`, `PartialEq`, no pointer but `Arc<Level>`. Step order: clock, player, enemies, boss, cat, coins, checkpoints, goal, spikes, contacts, pits. |
| Physics | `src/game/physics.rs` | `move_body`: axis-separated sub-steps of at most 4 px, against tiles only. Nothing that moves can be stood on. |
| Content | `src/game/level.rs`, `campaign.rs`, `worlds/` | One character per tile. A level is immutable once parsed, and shared by every clone of the world. |
| Bot | `src/game/autopilot.rs` | A* over clones of `World`, 400 to 12,800 nodes a search, keys held 12 ticks. |
| Consumers | `src/audio/`, `src/mood.rs`, `src/render/` | Read `World` and drain `GameEvent`. Nothing flows back. |

`World` being a value is the most useful property here: replay, search, and
comparison between two runs all come from it. Each feature below must keep it.

## Gameplay today

- One movement set for both heroes. Coyote time, jump buffer and variable height
  exist (`src/game/player.rs`).
- Lola's dash is the only expressive technique, and it ends by setting the speed
  to `RUN_SPEED`: it gives distance, never speed.
- Stomps keep the horizontal speed and set the vertical one. They already chain.
- Four enemies and three bosses, each with one fixed pattern. No randomness, so a
  level learnt once is played the same way for ever.
- Nothing in a level moves, opens or breaks, except enemies.

## Debt that the program will meet

| Debt | Where | Consequence |
|---|---|---|
| `Level` is immutable | `World::level` is an `Arc` | Breaking blocks, gates and fate zones need a copy on write. `Arc::make_mut` gives one without making clones dearer. |
| `Player::update` sees only tiles | `player.rs` | Moving platforms need a second argument. |
| The bot never runs, dashes only to the right from plain ground, and jumps only from the ground | `autopilot.rs`, `press` | What it finishes is possible at a walk. It cannot prove a technique: those need scripted inputs, or more keys for the bot. |
| `reach.rs` runs the player without a world | `tests/reach.rs` | It sees tiles, not platforms or enemies. Campaign levels must stay free of required moving parts. |
| `Progress` has no version | `journey.rs` | Missing fields default; renamed ones would be lost. Needed before phase 6. |
| Tests build `Input` field by field | `tests/mod.rs`, `world.rs` | Each new key touches them. |

## Gaps

| Capability | Exists | To modify | New | Out of scope |
|---|---|---|---|---|
| Replay | two lockstep runs (`tests/determinism.rs`) | | recorder, per-tick hash | replays as files for players |
| Momentum | gradual decay above top speed | end of the dash | wall rebound, Nico's bounce | |
| Level parts | solid, one-way, ice, spikes, false wall | | spring, moving platform, cracked block, gate, heavy plate | slopes |
| Heroes | character per run | `World` with an optional second hero | switch, helper, local co-op, slam, launch | online play |
| Cat | follow, hunt, fetch | whom it follows | scout | |
| Chance | none | | seeded streams, zones, Dice | quantum simulation |
| Opponents | fixed state machines | Hopper, bosses | habits, personalities, nemesis | learning models |
| Modes | campaign, single level | | Fate Run: graph, director, validation | generated geometry |
| Save | TOML, every field defaulted | | version, migration, bounded history | cloud saves |
| Art, audio | ASCII art, ABC scores | | sprites and cues for what is added | generated sprites, a second audio engine |

## Costs measured

- `cargo test --locked`: 318 tests, 6.2 s once built, on 4 cores.
- CI (`gate`): 55 s with a warm cache.

There is room: the phase 2 budget is 5 minutes.

## What other games answered

Only the questions this design raises. No mechanic is copied whole.

| Question | Source | Answer kept |
|---|---|---|
| Should a dash keep its speed? | [Celeste's `Player.cs`](https://github.com/NoelFB/Celeste/blob/master/Source/Player/Player.cs): a dash runs at 240 and ends at 160, above the run speed of 90; a wall met at speed gives it back for 0.06 s | The end of a dash must be worth more than a run, and decay must leave time to use it. We keep all the speed, as our decay is already gentle. |
| How do rooms stay fresh without generated geometry? | [Derek Yu on Spelunky](https://makegames.tumblr.com/post/4061040007/the-full-spelunky-on-spelunky): a path first, then templates by their place on it, then variable chunks in each | Graph first, authored rooms second, slots third. Supports GD-013 and GD-014. |
| How are encounters paced? | [Hades chambers](https://hades.fandom.com/wiki/Chambers_and_Encounters): rooms are authored, a door shows what is behind it, harder rooms pay more | Exits announce what they lead to. Tension and rest alternate by rule. |

Confidence: high for Celeste (source code) and Spelunky (its author); medium for
Hades (a wiki, no developer source found).
