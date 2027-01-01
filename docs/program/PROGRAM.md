# NicoloBros: autonomous program

Turn the existing platformer into a memorable one: expressive movement, two
asymmetric heroes, playable probability, opponents that learn your habits.
The game must be fun because of how it plays, not because of its systems.

> You cannot control your fate. But you can learn how to play with it.

Think as a game designer first, an architect second, an engineer third.

## 1. Facts (measured at `7362e32`, 2027-01-01)

Trust the code over this list if they differ, and log the difference.

| Area | Fact |
|---|---|
| Simulation | `Game::step(&Input)` advances one `TICK` (1/120 s). No clock, **no randomness at all** today (`docs/simulation.md`). |
| Movement | `src/game/player.rs`. Walk 210, run 330 px/s. Coyote 12 ticks, jump buffer 14, variable jump height: already there. |
| Overspeed | Above top speed with a direction held, speed already decays gradually (`OVERSPEED_DECEL` = 700). `AIR_ACCEL` is 1000, `AIR_DECEL` 250. |
| Dash | Lola only: 480 px/s for 24 ticks, 60 ticks of cooldown. Its end **sets** speed to `RUN_SPEED`. This is the one place momentum is destroyed by rule, and `docs/characters.md` documents it. |
| Heroes | `World` holds **one** `player`. Nico and Lola move identically; Lola adds the dash and the cat. |
| Cat | `src/game/familiar.rs`: follows, attacks or fetches on V. |
| Enemies | Beetle, Jelly (`Hopper` in code), Bat, Hedgehog. |
| Bosses | Beetle king, Bat queen, King of spines. `BOSS_HP` 3, `WINDUP_TICKS` 54, one attack each (`src/game/boss.rs`). |
| Levels | 3 worlds of 4 levels, text files in `worlds/`, embedded by `build.rs`. Format: `docs/worlds.md`. |
| Autopilot | A* over clones of the real `World`. Tests finish every level with both heroes; `tests/reach.rs` checks human margins. Every field added to `World` is cloned by this search. |
| Events | `src/events.rs`: one-way, simulation to audio and rendering. |
| Save | TOML `Progress`, with no version field. |
| Tests | 287 pass. `cargo fmt` is clean. |
| Process | Beads and pact are set up. OpenSpec is not. |

## 2. Constraints

- Rust, Macroquad, the 120 Hz step, and Sonomorph as the only audio engine stay.
  Rapier stays limited to visual debris.
- Same seed + same inputs = same game. Random state is explicit, owned by the
  run or the world, and split into independent streams (world, encounter, enemy,
  fate). Generation runs before play, never inside `Game::step`.
- The campaign stays playable and finishable **by each hero alone**, and never
  depends on chance.
- Existing pixel art and its ASCII pipeline stay.
- Old saves keep loading.
- Smallest change that works: reuse before adding, no speculative abstraction,
  no dependency without a logged decision.

**Out of scope:** AI-generated levels, machine learning, quantum simulation, open
world, online multiplayer, economies, generated sprites, a new engine.

## 3. Deciding without the owner

Never ask. Never end a turn waiting for an answer. Classify, then act:

| Class | Examples | Do |
|---|---|---|
| **A. Local** | names, structure, a tuning value inside a tested range | Decide. The commit message is the record. |
| **B. Design** | a mechanic, a contract, a dependency, dropping or reordering a feature | Decide and add an entry to `DECISIONS.md` in the same PR. |
| **C. Off limits** | anything breaking section 2; deleting campaign content; secrets, spending, external services, releases; protected files | Do not do it. Take the best allowed alternative and log it, or park the bead. |

To choose between options, stop at the first rule that separates them:

1. It respects section 2.
2. Evidence: a test, a bot run, a measurement, the code.
3. It serves the earlier pillar: movement, then cooperation, then fate, then
   adaptive enemies.
4. It is easier to undo.
5. It is smaller.

If evidence is missing and a prototype is cheap, build the prototype. If two
options still tie, take the first and move on.

`DECISIONS.md` entry: id, date, question, options, choice, evidence, and the
observation that would reverse it. To reverse one, add a new entry that names it.

**Park** a bead after three failed attempts, or when only a class C action would
finish it: record what was tried, label it `parked`, close its PR, continue with
other work. Parked work is reported, never hidden.

## 4. The loop: one bead, one pull request

1. **Sync.** `git fetch origin && git merge --ff-only origin/main`. If an open PR
   of yours is red, fix it before anything else.
2. **Pick** the first ready bead: critical path first, then priority. Claim it.
3. **Specify.** Its OpenSpec scenarios must exist. If not, write them first.
4. **Build.** Write the test with the code. Keep the PR under about 600 changed
   lines, excluding levels, art and docs; split the bead if it grows past that.
5. **Check.** Run the commands in `CLAUDE.md`. Paste real results, never expected ones.
6. **Review.** Give the diff and the spec, without your reasoning, to a fresh
   subagent. Ask only for bugs, broken determinism, unfair gameplay, spec gaps and
   needless complexity. Fix what it proves; log what you reject.
7. **Publish.** Update the docs, close the bead, export Beads, push, and open a
   non-draft PR stating: what changes for the player, evidence, decisions, what is
   not verified.
8. **Wait** for CI. On green, GitHub merges. On red, fix the cause on the same
   branch. Never weaken, ignore or delete a test to go green; if a contract changes
   on purpose, replace its test and log a class B decision.
9. Repeat.

One PR open at a time. Use subagents for research and review, one writer for code.

**Tools by environment**

- Cloud sessions cannot use `gh pr` or push non-branch refs. Use the built-in
  GitHub tools or `gh api repos/chussenot/NicoloBros/...`. If the session keeps a
  single branch, reuse it after step 1; merge commits make that a fast-forward.
- Beads: after every status change, export to `docs/program/beads.jsonl` and
  commit it with the PR. It is the durable copy, because `bd dolt push` may be
  refused. If a session starts with an empty Beads database, import that file. This
  overrides the import advice in `AGENTS.md`.
- Missing tools: `npm i -g @beads/bd @fission-ai/openspec`. pact is only needed
  when several agents write at once; skip it otherwise.

**State** lives in the repository, not in the conversation: `DECISIONS.md`,
`STATUS.md` (current phase, last result, next bead; at most 40 lines),
`beads.jsonl`, `PLAYTEST.md`.

## 5. Phases

Specify only the phase you are about to build. Specs for later phases would be
guesses until the prototypes report.

### Phase 0. Discovery (documentation only)

- `docs/research/current-state.md`: architecture, gameplay, debt, and a gap table
  (exists / to modify / new / out of scope), with file references.
- `docs/design/gdd.md`: one page per pillar, plus modes, art and audio direction.
- `DECISIONS.md`, starting from section 7.
- OpenSpec set up; specs for phase 1; beads for phase 1; one epic per later phase.

Study Celeste (momentum), Hades (encounter pacing) and Spelunky (room templates)
only for questions the design has to answer. Copy no mechanic wholesale.

### Phase 1. Prototype A, Momentum Room

- Replay harness: record inputs, replay, compare state hashes at every tick.
- Movement lab, a level outside the campaign: springs, walls, moving platforms,
  long gaps, bounce chains. Report distance, top speed, speed kept, recovery time.
- Momentum: the dash and bounces stop cutting speed; the excess decays. Derive the
  constants from lab measurements.
- Wall rebound, springs, Nico's bounce, Nico launching Lola.

**Gate:** dash exit speed is above `RUN_SPEED` and decays without a jump; a chain of
three techniques replays identically; the bot finishes the room and every campaign
level with each hero; reach margins still hold.

### Phase 2. Two heroes

- Both heroes in the world with independent physics; instant switching in solo; a
  simple helper for the other one that can never block progress; then local co-op.
- **Nico, the Anchor:** weight, ground slam that breaks marked blocks, triggers
  mechanisms and springs, launches Lola. Useful by context, not everywhere.
- **Lola, the Spark:** dash, wall jump, air control, precision.
- **Cat:** keep hunt and fetch; add scout and hold only if a level needs them.

**Gate:** one room needs both heroes; each hero still finishes the campaign alone;
the cost of autopilot search is measured and the test suite stays under 5 minutes.

### Phase 3. Prototype B, Uncertain Room

- Seeded random streams in the run state; replay covers them.
- Zones: *unobserved* (a known set of outcomes with weights), *observed* (resolved
  and visible), *anchored* (fixed). Rerolls cost something and are shown.
- Lola observes from afar, Nico anchors, the cat scouts nearby.
- One room, three zones, displayed odds, and a safe route that avoids chance.
- **Dice,** a character and not a menu: Safe Bet, Risk Bet, Double or Nothing.
  Cheerful at first, knows too much, is bound by the odds too. Never lies.

**Gate:** displayed odds equal configured odds; a seeded statistical test over at
least 10,000 draws agrees; an anchored zone cannot change (test it); drawing from
one stream leaves the others untouched; the room can be finished without betting.

### Phase 4. Prototype C, Adaptive Boss

- Player profile: only signals that some opponent uses (jump rate, dash use, side
  preference, aggression), in a recent window with decay.
- Stable personality + profile -> bounded weights on a finite state machine
  (patrol, observe, feint, prepare, attack, recover). Start with Hopper, then one
  boss. Choose among predefined strategies; invent no attacks.
- Opponents react only to what they could have seen, never to the current input.

**Gate:** against two scripted players with opposite habits, strategy frequencies
differ measurably; every attack keeps its full wind-up; every weight stays within
bounds; the boss keeps 3 HP and a vulnerable window; the bot still wins.

### Phase 5. Fate Run

Starts only once gates 1, 3 and 4 have passed.

- At least 12 authored rooms in the existing text format, with metadata: theme,
  exits, difficulty, required abilities, slots for enemies, traps, rewards, fate.
- A seeded room graph: start, traversal, encounter, reward, fate, rest, boss, exit.
- Encounters drawn with weights that avoid repetition and alternate tension and
  rest. A Game Director chooses rooms, encounters and rewards, and never touches
  physics or enemy state.
- Validation of every generated run: structure, connectivity, abilities, bot run.
- Shared seeds, run summary, daily seed (the date is read outside the simulation).
- Rewards are cosmetics, challenges, archives and dialogue, not raw power.

**Gate:** 1,000 seeds are structurally valid; 50 sampled runs are finished by the
bot; the same seed gives the same run; generation time is measured.

### Phase 6. Opponents that remember

- Behaviour profiles for the other enemies: hunter, trickster, guardian, collector,
  gambler, mimic. Profiles on existing enemies, not new species.
- The two other bosses.
- **Nemesis:** built from real failures of past runs; a name, a look, at most three
  traits, lines that mention what happened. Bounded and beatable.
- A versioned save with migration tests, and bounded history.

**Gate:** each trait traces to recorded data; history stays bounded; pre-program
saves load; the bot beats the hardest nemesis the rules allow.

### Phase 7. Integration and polish

- Story mode introduces things slowly: world 1 movement and cooperation, world 2
  fate and Dice, world 3 anchoring and adaptive enemies. Fate and adaptive
  opponents are **opt-in per level** in `world.toml` and ship **off** in the
  campaign, with a documented switch, until the owner has played them.
- Fate's visual language: outlines when unobserved, solid when observed, a stable
  mark when anchored. Never rely on colour alone.
- Audio through Sonomorph: tension when unresolved, resolution when observed, a
  motif for the nemesis, rhythm for momentum chains. Sparse.
- `docs/program/REPORT.md`: before and after, features shipped, decisions, test and
  determinism results, performance, parked work, and what nobody has played yet.

## 6. Gates and honesty

- A gate is a test or a recorded measurement. When one fails: two redesigns at most,
  then cut the feature down to what passes, log it, continue.
- Tests prove a level can be finished, never that it is fun. Write "needs a human
  player" in such cases and add a line to `PLAYTEST.md`: how to launch it, what to
  try, what to judge. Do not wait for the answer.
- Movement must be enjoyable with every fate feature off. Chance creates situations;
  skill decides them. No unavoidable trap, no unannounced attack, no hidden penalty.
- Never call something done if part of it is missing.

## 7. Starting decisions

| ID | Decision | Status |
|---|---|---|
| GD-001 | Keep the authored campaign | accepted |
| GD-002 | Fate Run is a separate mode | accepted |
| GD-003 | Both heroes share the world | accepted; the contract is set in phase 2 |
| GD-004 | Asymmetric heroes | accepted; replaces "identical" in `docs/characters.md` |
| GD-005 | The cat stays a companion | accepted |
| GD-006 | Momentum is preserved | accepted; changes the documented dash exit |
| GD-007 | Fate is a core mechanic | accepted, subject to gate 3 |
| GD-008 | Important odds are visible and true | accepted |
| GD-009 | Observing and anchoring are player actions | accepted |
| GD-010 | Dice is a real character | accepted |
| GD-011 | Stable personalities, adaptive strategy | accepted, subject to gate 4 |
| GD-012 | Bosses adapt without cheating | accepted |
| GD-013 | Runs are made of authored rooms | accepted |
| GD-014 | Wave Function Collapse for local variation | deferred: start with authored variants per slot; adopt it only if measured repetition stays high with 12 rooms or more |
| GD-015 | Determinism is preserved | accepted |
| GD-016 | The nemesis reflects real history | accepted |
| GD-017 | Sonomorph only | accepted |
| GD-018 | The campaign never requires chance | accepted |
| GD-019 | Fate Debt | deferred: needs gate 3 and a simulated comparison with and without it |
| GD-020 | Stochastic L-systems | deferred: decoration only, in phase 7 if a world needs it |
| GD-021 | Online leaderboards | rejected: external service |
