# Worlds

How worlds, levels, monsters and difficulty are described, and how to add
more. Everything is a text file under `worlds/`; no code changes are needed for
a new world or level, except one line in a test (see [Adding a level](#adding-a-level)).

```
worlds/
  1-meadow/
    world.toml   names, theme, and each level's rules
    map.txt      the map: places, and the paths drawn between them
    1.txt 2.txt  levels
    3.txt        the boss
    star.txt     the secret level
  2-caverns/ ...
  3-glacier/ ...
```

`build.rs` embeds every folder of `worlds/` in the game, in name order: the
number in front sets the order. A mistake in a file (an unknown character, a
path that leads nowhere, a level without a map) makes `cargo test` fail with
the file's name and the reason.

## `world.toml`

```toml
name = "The Green Meadow"
theme = "meadow"          # meadow, cave or glacier

[levels.1]                # 1.txt, and `1` on the map
name = "First Steps"
enemy_speed = 0.8         # 1 when left out; from 0.1 to 5
time = 300                # seconds; 300 when left out
fate = "option"           # zones and bets: "on", "option" or "off"; off when left out
adaptive = "option"       # opponents learn and have tempers: likewise

[levels.star]             # star.txt, and `*` on the map
name = "Cloud Garden"
time = 200
```

The theme sets the tiles' colours, the background, the map's look and the
music. Difficulty is these two numbers plus what is placed in the level.

## Levels

One character per 32-pixel tile; every row has the same width. Use at least 18
rows; higher levels scroll.

| Char | What |
|---|---|
| `.` | air |
| `#` `B` `=` | ground, brick, one-way plank |
| `i` | ice: solid, and slippery |
| `~` | spring: solid; throws up whoever touches its top, about 7 tiles, with their speed along the ground kept. Not a landing: a chain of stomps goes on |
| `X` | cracked block: solid, until Nico slams down on it. Back after a lost life. Lola cannot break it, so no campaign level may need it |
| `_` | plate: while Nico stands on any plate, every gate of the level is open. Lola is too light. Needs a floor under it |
| `H` | gate: solid while closed. All the gates of a level open and close together, and wait to close until no hero or monster is in any. Like `X`, no campaign level may need one |
| `-` `\|` | moving platform: a run of `-` glides along its row, a run of `\|` up and down, through air, at most five tiles each way, at 120 px/s. One-way like a plank. It starts where it is drawn, right or down, after every lost life too |
| `%` | false wall: looks solid, is not; turns transparent with the player in it |
| `^` | spikes |
| `o` | coin |
| `P` `C` `G` | start, checkpoint, goal (one `P`, one `G`, at least one `C`) |
| `S` | secret exit, at most one; the map then needs a `:` path from the level |
| `0`-`9` | the cells of a zone, decided during the run: see [Zones](#zones) |
| `D` `$` | Dice, at most one, on a floor; and the blocks of the bets, three of them in reading order: Safe, Risk, Double or Nothing. Solid. See [Dice](#dice) |
| `w` `h` `b` `s` | monsters, below |
| `K` `V` `Z` | bosses, below; at most one. The goal stays shut until it is beaten |

`P C G S` and bosses need a floor right under them; monsters may drop onto one,
and bats need none.

### Monsters

| Char | Monster | Behaviour | Stomp it? |
|---|---|---|---|
| `w` | Beetle | walks, turns at walls and ledges | yes |
| `h` | Jelly | crouches, then hops at the player | yes |
| `b` | Bat | flies five tiles each way, in waves; passes through planks | yes |
| `s` | Hedgehog | walks slowly | **no**: jump over it, or send Lola's cat |

### Bosses

Three stomps each. Each has one attack, and always shows it is coming for
0.45 s. Lola's cat leaves bosses alone.

| Char | Boss | Attack | When to stomp |
|---|---|---|---|
| `K` | Beetle king | charges, and is dazed when it hits the arena's edge | any time |
| `V` | Bat queen | dives at the player, then rests on the ground | best while it rests |
| `Z` | King of spines | rolls across the arena and back | only while it lies dazed on its back |

The arena is the flat floor around the boss: walls or ledges end it, and it must
end within 16 tiles of the boss on each side (a test checks).

### Zones

A zone is air until a hero sees it. Then all its cells become one tile, drawn from its table.
The table is a line under the map: the zone's digit, then tiles and weights.

```
..........1111......
P.C..............G..
######........######

1: = 3, ~ 2, ^ 1
```

Three times in six this is a plank, twice springs, once spikes.

- Tiles: `.` `#` `B` `=` `i` `^` `~`, each once. Weights: 1 to 1000, none under 1 % of the
  total.
- Lola sees a zone from 16 tiles, Nico from 10, and twice that below them: half a second or more
  before they can touch it, running, dashing, falling or slamming (a test plays each).
- A zone with a monster or the cat in it waits until they are out, and so does one within 4
  tiles of a hero somebody plays: nothing appears under whoever has just jumped out of it. Keep zones
  5 tiles away from the start and the checkpoints (`validate` checks).
- A boss does not fight on a zone: its arena ends there.
- **Nico anchors:** a slam that lands on a zone or on the next tile fixes it for the rest of
  the run. Free.
- **The party shakes:** every zone that was seen and not anchored is drawn again. It costs 2
  coins, then 4, then 6... It is refused, for free, when somebody is on or in one of these zones,
  or when a hero who is played would be there within half a second, going on as they do.
- Zones are drawn from the seed of the run (`docs/simulation.md`), and stay what they are after
  a lost life.
- No campaign level may have one. Whatever its zones become, a room must have a way through: test
  it with many seeds. The bot plans on copies of the world, seed included, so it knows what a zone
  will be and a player does not.

## Maps

| Char | What |
|---|---|
| `<` | where the hero arrives; also the way back to the previous world |
| `>` | the way to the next world |
| `1`-`9` `*` | levels; `*` is the star |
| `-` `\|` `+` | a path: straight, straight, corner |
| `:` | the same, for a path only a secret exit opens; one cell of it is enough |
| `t` `m` `w` `.` | tree, mountain, water, nothing |

```
..............*-----+.....
..............:.....|.....
......+---1...:.....|.....
......|...|...:.....|.....
.<----+...+---2.....+-->..
..............|........|..
..............+----3---+..
```

A path joins two places and never forks. Finishing a level opens every path
that leaves it, except the `:` ones, which its secret exit opens. The level
connections exist nowhere else: the drawing is the data.

## Adding a level

1. Draw `worlds/<world>/<n>.txt`, add `[levels.<n>]` to `world.toml`, and put
   `<n>` with its paths on `map.txt`.
2. Add its name to the `levels!` list in `src/game/tests/worlds.rs`. A test
   fails until you do. From then on, `cargo test` plays it:
   - a bot finishes it with both characters, by its goal and, if it has one, by
     its secret exit, running the real simulation;
   - a separate check walks it with a margin for human hands: the goal must be
     reachable at walking speed with no dead ends, and so must every coin.
3. Look at it: `cargo run --release -- --level 1-4`, or watch the bot with
   `--autoplay --level 1-4`.

The tests prove a level can be finished. They cannot say if it is fun, or too
hard: play it.

A new world is a new folder with the same files. The world before it needs an
exit `>` on its map: the third one, now the last, has none yet. A new monster, boss or theme
is code: `src/game/enemy.rs`, `src/game/boss.rs`, and `Theme` in
`src/game/level.rs`; the compiler then points at each place to complete.

## Dice

Dice stands at `D` and offers three bets, one for each `$`. To bet, stand under a block and jump
straight up. Running into one is not a bet.

| Bet | Stake | Prize | Odds |
|---|---|---|---|
| Safe | 2 coins | 3 | 83 % |
| Risk | 3 | 10 | 33 % |
| Double or Nothing | all of them, 1 at least | twice as many | 50 % |

Each is good once in a run, a lost life included. What a block shows and what Dice says are read
from the table that decides. Put the blocks over a flat floor, away from pits: nobody should have to
jump there. No room may need a bet.

## Rooms of a fate run

`rooms/NAME.txt`, listed in `ROOMS` in `src/game/run.rs`: a few lines that say what the room is for,
an empty line, and a level.

```
name: The Attic
kind: reward
difficulty: 1
themes: meadow cave glacier
```

- `kind`: `start`, `traversal`, `encounter`, `reward`, `fate`, `rest`, `boss` or `exit`.
- `difficulty`: from 1 to 3. Later stages ask for harder rooms.
- `themes`: those it may be drawn in.
- `needs: Lola` or `needs: Nico`, if only one of them can cross it.

Four characters are slots. Three are filled when the run is drawn, the last as the room is entered:

| Slot | Becomes |
|---|---|
| `e` | a monster of the pack that waits there |
| `t` | spikes, or nothing |
| `r` | a coin, or nothing |
| `n` | in a boss room, the monster a nemesis brings, or nothing |

A second exit `S` makes the room a fork. Where a run has only one way on, `S` is taken out: every
fork is a choice. Put both exits where a player can go and look.

The tests fill each room in every way and check that it is a level. The bot crosses them all, by
each exit, without losing a life, and every exit and coin is in reach at walking speed.

## Fate and learning opponents in the campaign

Both are switched level by level in `world.toml`:

| Value | The level has them |
|---|---|
| `"off"`, or left out | never |
| `"option"` | with `--fate` |
| `"on"` | always |

Today 2-1 and 2-2 have zones as an option, and Dice in 2-2; 3-1 and 3-2 zones; 3-1 opponents with
tempers; 3-3 as well, and a king of spines who holds attacks back. None is `"on"`: nobody has judged them yet, and the
campaign never requires chance. To ship one, change its `"option"` to `"on"`; a test that holds the
campaign free of chance has to change with it, on purpose.

Without the option each zone is the **first** tile of its table, so name the tile the level was
made with first, and the blocks of the bets and Dice are not there. A zone may only be where the
level can be crossed whatever it becomes: a test tries them all, as each hero.

## Labs

`labs/NAME.txt` is a room to try one idea in: the same format, no map, no save.
Add it to `LABS` in `src/game/lab.rs` and start it with `--lab NAME`. What the
momentum room measures is in [movement-lab.md](research/movement-lab.md). The `duo`
room needs both heroes: start it with `--both`. The `fate` room has Dice, three zones on its
upper way and none below. In the `king` room, opponents learn the party's habits:
two jellies, then the beetle king.

Rules for a room with gates:

- A stretch that gates close off on every side needs an exit of its own, or a plate at the
  gate that Nico reaches first: a helper who is called follows, and of two players the
  second is brought back to the first, whoever of them is Lola. Then nobody holds the plate.
- A plate that Nico must not use alone is more than two tiles from the gate.
- The bot plays one hero and does not know about plates: a room that needs both has
  its own test, as `duo` does.

## The save

The progress (lives, score, coins, best score, character, one hero or both, place, finished
levels, and how fate runs went) is one TOML file:

| System | File |
|---|---|
| Linux | `$XDG_DATA_HOME/nicolo_bros/save.toml`, by default `~/.local/share/...` |
| macOS | `~/Library/Application Support/nicolo_bros/save.toml` |
| Windows | `%APPDATA%\nicolo_bros\save.toml` |

It is written when a level or a fate run ends, and as the hero moves on the map. Levels are
named by folder and id (`1-meadow/2`), so renaming a world folder forgets the
progress in it; adding levels or worlds does not. A file that makes no sense is
renamed `save.toml.bad` (or `.bad2`...) and the game starts afresh.

The file has a `version`. One without it is from before there were any, and loads. One from a later
game is neither read nor written over: the title screen says so, and nothing is kept.

`--save PATH` uses another file and `--new-game` starts the campaign over. Games with
`--start`, `--level`, `--lab`, `--autoplay` or `--frames` leave the usual save alone.
