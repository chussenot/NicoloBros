# Report of the autonomous program

From `7362e32` (2027-01-01) to the end of phase 7 (2027-01-02), in 40 pull requests, #7 to #47 but for #14.
Every gate passed and no bead is parked.

Tests prove that levels can be finished and that rules hold. **They do not prove that anything here is fun:
no human has played, seen in motion or heard any of it.** [PLAYTEST.md](PLAYTEST.md) lists what to try.

## Before and after

| | Before | After |
|---|---|---|
| Movement | a dash that ends by cutting speed | speed is kept and decays; springs, moving platforms, wall rebounds (Lola), bounces (Nico) |
| Heroes | one at a time, moving alike | two with moves of their own: switched at any time, or two players on one keyboard |
| Chance | none | zones with their odds written on them, Nico anchors, the party shakes, three bets with Dice; all seeded |
| Opponents | one attack each, always the same | jellies and bosses that learn habits, five tempers, a nemesis made of your falls |
| Modes | a campaign | a campaign, fate runs, a run of the day |
| Sound | music that follows the play | the same, and it grows tense near chance, resolves, marks chains and announces the nemesis |
| Tests | 287 | 619 |
| Test suite | 6 s | 12 s, for a limit of 5 minutes |

## What to launch

| To see | Command |
|---|---|
| The campaign with both heroes | `cargo run --release -- --both` |
| Two players | `cargo run --release -- --two-players` |
| The four labs | `--lab momentum`, `--lab duo`, `--lab fate`, `--lab king` |
| A fate run | **R** on the title screen; **T** for the run of the day |
| Chance and learning opponents in the campaign | `cargo run --release -- --fate --level 2-1` |

## Gates

| Gate | Result | What was asked, and where it is proved |
|---|---|---|
| 0 | passed | discovery written down before code: [current-state.md](../research/current-state.md) |
| 1 | passed | techniques chain, replays are exact, reach margins hold: `tests/labs.rs`, `replay.rs`, `dash.rs`, `reach.rs` |
| 2 | passed | a room needs both heroes, each level needs only one, the search stays cheap: `tests/gates.rs`, [search-cost.md](../research/search-cost.md) |
| 3 | passed | the odds shown are the odds drawn, and no bet or shake is ever needed: `tests/fate.rs`, `dice.rs`, `chance.rs` |
| 4 | passed | opponents adapt, within bounds, with every warning whole; a bot who cannot know wins 12 of 12: `tests/adaptive.rs`, `habits.rs` |
| 5 | passed | 1,000 seeds are sound for each of 3 parties, the bot finishes 54 runs, the same seed gives the same run, 3,000 runs are drawn in 0.26 s: `tests/run.rs` |
| 6 | passed | each trait of a nemesis comes from recorded falls, 20 at most; old saves load; the bot beats every nemesis: `tests/nemesis.rs`, `render/save.rs` |
| 7 | passed | the plan names no test for this phase. Held to: without `--fate` the campaign is free of chance, tile for tile; with it, each hero finishes the five levels whatever chance decides: `tests/worlds.rs` |

## Determinism and performance

- The same seed and the same inputs give the same world, tick by tick, compared by a hash of it
  (`tests/replay.rs`). Chance has streams of its own for the world, encounters, enemies and fate.
- The bot plays the campaign in 71,116 ticks, exactly as at the end of phase 2: what came later does not
  touch a game that does not ask for it.
- A copy of the world costs 105 to 119 ns, and planning all 24 campaign runs 4.5 to 4.7 s. Before phase 2 these were
  96 to 106 ns and 3.8 to 4.6 s.
- **Not measured:** the frame rate on a real GPU. Frames were only drawn in software.

## Cut, or not built

| What | Why |
|---|---|
| The trickster, sixth of the profiles | A walking monster has no attack to fake. The beetle king's feint is that role (GD-045). |
| Feints of the queen and the king of spines | Unfair: measured, there was no answer to them. They hold attacks back instead (GD-046). |
| Springs, platforms, plates and cracked blocks in world 1 | The plan has world 1 introduce movement and cooperation. Its levels are as they were: the new parts are in the labs and in fate runs (GD-050). |
| Cosmetic rewards and challenges for runs | Runs keep an archive, and nothing else (GD-043). |
| Wave Function Collapse | Repetition comes from how few rooms there are of each kind, not from inside them (GD-044). |
| Fate Debt, stochastic L-systems | Deferred from the start, and nothing since asked for them (GD-019, GD-020). |

## Worth knowing

- **`--fate` ships off.** Nobody has judged it. To ship a level with it, change its `"option"` to `"on"` in
  `world.toml` ([worlds.md](../worlds.md)).
- **The king of spines is the hardest thing here for Nico.** With `--fate` the bot lost 7 lives in 40 fights. It
  won them all.
- **Two runs share about 65 % of their rooms.** More rooms are the cheapest way to more variety.
- **Bets use the coins of the save**, and entering a level again opens them again. Coins buy nothing but
  bets and shakes (GD-048).
- **The sound was measured, not heard.** A review found a clipped motif and an inaudible tension that way. An ear
  will find other things.
- **Reviews earned their cost.** A fresh reader, given the change and the specification and not the reasoning, found
  real faults in most features. Tests written beside the code had missed them: unfair feints, a switch no test
  held, hunters who saw through floors.

The 29 decisions since the start, GD-022 to GD-050, are in [DECISIONS.md](DECISIONS.md), each with what would
reverse it.

## Where to start

1. `--both --level 1-2`: is a helper good company? Everything in phase 2 rests on it.
2. **R**, a few times: do runs breathe? Then reach a boss after three falls, and meet your nemesis.
3. `--fate --level 2-1`, then without: which is better? That decides the switch.
