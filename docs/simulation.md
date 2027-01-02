# Simulation timing

The simulation runs at a fixed **120 Hz**. Rendering never advances it.

## The contract

- `TICK` is `1.0 / 120.0` seconds (`src/game/mod.rs`).
- `Game::step` advances the game by exactly one `TICK`. It takes no clock, no
  frame time and no randomness, so the same inputs give the same game on any
  machine, and the whole game runs headless in tests.
- Durations in the simulation are counted in ticks (for example
  `COYOTE_TICKS`, `INVULN_TICKS`, `HOPPER_CROUCH_TICKS`) or multiplied by
  `TICK` (velocities, gravity). The level timer is
  `TIME_LIMIT_SECS * TICKS_PER_SEC`, with `TICKS_PER_SEC = 120`
  (`src/game/world.rs`).

## The accumulator

`FixedStep` (`src/render/timestep.rs`) turns frame time into a step count.

- `FixedStep::new(TICK)` is built once in `App` (`src/render/app.rs`). A step
  size that is not finite and positive falls back to `1/120`.
- `advance(frame_secs)` adds the frame to the accumulator and returns how many
  steps to run now. The remainder carries to the next frame.
- The frame is clamped to `0..=MAX_FRAME_SECS` (0.25 s). NaN and infinity
  count as 0. A long stall therefore owes at most 30 steps instead of a
  catch-up spiral.
- A step's worth within 0.1 % of `TICK` counts as a step, so a 1/60 s frame
  is exactly two steps every frame.

## Rendering never advances the simulation

`App::update` is the only caller of `Game::step`. Each frame it:

1. Runs `self.clock.advance(frame_secs)` and calls `Game::step` that many
   times, building an `Input` for each step.
2. Drains `Game::drain_events` once, for the sound and the visual feedback.
3. Draws from the read API (`Game::world` and what it exposes).

Drawing reads the world through shared references. A frame that owes zero steps draws the same world, and a
paused game still draws, but `Game::step` on `Screen::Paused` does not touch
the world.

Render-side animation (camera, screen timers, effects) runs on `visual_dt`,
the frame time clamped to `MAX_VISUAL_DT` (0.1 s) in `src/render/app.rs`. It
never feeds back into the simulation.

## What reads the tick count

- `World::tick` (steps played this session) is the animation clock for
  entity drawing (`src/render/entities.rs`) and lets `App` detect a fresh run
  (`last_world_tick`).
- `Game::ticks` counts every step since start, including on the title screen.
- `World::time_left_secs` derives the HUD timer from the tick budget.

## Edge inputs

`*_pressed` fields of `Input` are edges. Set them for one step only, or a
press is seen twice (a doubled `pause_pressed` would pause and unpause). `Controls::stepped` (`src/render/input.rs`) spends them after the first step
of a frame.

## Chance

`src/game/chance.rs`. A seed makes four streams of random numbers: world, encounter, enemy and
fate. Each use draws from its own, so one more draw for a monster does not change what fate has in
store.

A `Table` is a list of outcomes with weights. What the screen shows (`shares`) and what
happens (`draw`) read the same table: the odds shown are the odds used. Shares are whole
percents that add up to 100. An outcome under 1 % is refused: it would be shown as 0.

No campaign level draws a number, and no step may ask for one from anywhere else. The seed comes
from outside: the program takes one from the clock when it starts, or from `--seed N`, and each level
entered gets the next one.

## Opponents that learn

`src/game/habits.rs`. In a level whose rules say `adaptive`, the world keeps three habits of the
party, each from 0 to 1: in the air, dashing, close. They are noted at the end of a step, only
while an opponent attacks within 13 tiles, and they fade in a few seconds of attacks. Of a hop only
the way down counts: before that, somebody who will jump over it has not had time to. All
opponents of a level share them.

A jelly picks its next hop when it starts to crouch: a pounce, a long hop or a high one. The
crouch shows which: stretched forward for a long hop, drawn up for a high one. The draw
comes from the enemy stream, and habits weigh it within `MIN_WEIGHT` and `MAX_WEIGHT`. Without
`adaptive` nothing is noted or drawn. No campaign level has it.

A boss picks a plan as it starts to wind up, from the same stream:

| Plan | What he does | Drawn more against |
|---|---|---|
| charge | rushes to the wall, and is dazed | |
| feint, the beetle king only | stops after 3 tiles, unless the wall comes first, winds up again in full, charges | whoever jumps as soon as he rushes |
| hold | winds up, looks ready, waits 0.35 s more, charges | whoever dashes before he moves |

The habit of dashing is noted once for each attack, on the step he looks ready. Nothing shows the plan. The queen
and the king of spines do not feint: a dive cut short ends over the hero with no time to answer the
next one, and a roll bounces off walls. Each rush across the arena still follows a whole wind-up, and ends in a daze.

### Tempers

`src/game/temper.rs`. In a level whose opponents learn, each beetle and hedgehog has one temper for
life, drawn from the world's seed and its number: hunter, guardian, collector, gambler or mimic. Twice
a second it may turn round or change pace, from where heroes were before the step. It sees 8 tiles
along its floor, and not through walls, floors or over a gap. A mark over its head says which it is.

### The nemesis

`src/game/nemesis.rs`. Each life lost in a run leaves a `Fall` in the save: what took it, where, how
many steps of it in that room were spent under attack and how many of those in the air, how many
times a boss looked ready to somebody who can dash and how many of those with the dash spent. Being
thrown back by a hit does not count. The last 20 are kept. Entering the boss room
of a run started with **R** or `--run` alone (`Game::start_own_run`), three falls or more make the boss a nemesis, with up to three
traits:

| Trait | Comes from | Does |
|---|---|---|
| Sly or blunt, the beetle king only | in the air 60 % of the time under attack or more, or 25 % or less | expects it, so feints more, or less |
| Patient | dash spent before 60 % of a boss's attacks or more | expects it, so holds more attacks back |
| Guarded | two falls or more to one kind of monster | brings one |

An expectation is where its habits start, and it fades like any, once the fight is on. Hits, warnings
and dazes are those of any boss. Beaten, it forgets every fall. The run of the day, and a run from
a seed, have none.

## Fate runs

`src/game/run.rs`. `Plan::draw(rooms, seed, party)` makes a whole run before its first step: rooms,
what is in them, and where each exit leads. It uses the world stream for rooms and the encounter
stream for what fills them, and takes about 0.1 ms. Each room is then a `World` with a seed of its
own: what happens in one says nothing of the next.

The `Director` picks rooms and opponents by weight. It never repeats a room, never sends the same
opponents twice in a row on any way through, and goes easy after something hard. It never touches a
world in play. `Plan::check` is what every run owes its player; a test draws 3,000.

`Run` plays a plan: `Game::start_run` from the title, then `run.leave(world)` and `run.enter()` at each
exit. Lives, score, coins, who is played and what opponents learned go on; hearts are full in each
room. The run keeps to itself: of the campaign's `Progress` it only changes `archive`, runs played and
won, the best score and the furthest room.

The day's seed is the number of days since 1970 in universal time, read by the program.

One run is written out in `a_seed_is_the_same_run_everywhere`. A new room or a change to the director
changes it, and every seed players have shared: do it on purpose.

## Replays

`src/game/replay.rs`. A `Recording` is where a run starts (level, party, seed, what opponents already
know of the party) plus one `Input` per
tick. `Recording::hashes` plays it and returns `World::state_hash` after every
tick; `first_difference` names the first tick where two runs part. The hash
covers every field of `World` but the level itself, which a recording fixes. What a
step changes in it, broken blocks and gates, has fields of its own: compare runs of the same level. A new field does not compile until someone
decides how it is hashed.

## Sessions

`src/playtest/`. `--playtest NAME` writes what somebody plays to `docs/phase-8/sessions/NAME.session`, one
part for each launch of the game: how it started, then for each frame its length and the `Input` of every
step. `src/game/setup.rs` has everything a `Game` depends on before its first step; `App` starts its game
from a `Setup` and so does `Part::replay`. What starts a run from the title screen outside `Game::step` is
written too. A new way to change the game between two steps has to go through there, or its sessions do
not replay.

Once a second, and when the window closes, the file holds `Game::state_hash`. The replay compares them and
names the first that differs: another commit, or a bug. The format is described in `src/playtest/tape.rs`.

`--report FILE` plays a session again and says what happened: `reader.rs` watches it, `report.rs` writes it
down. A moment is written `2/480 (0:04)`: part 2, step 480 of its game. A place is a column and a row of the
level's file, from 0. `--clip FILE --at 2/480` shows that moment in the window: `clip.rs` gives the recorded inputs in place of the keys. Something new in the game that a session should tell of goes into `reader.rs`.
