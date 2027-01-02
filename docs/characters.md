# Characters

Two playable characters. Code: `src/game/character.rs`.

| | Nico | Lola |
|---|---|---|
| Look | the original hero | recolour of Nico, same sprites, same size |
| Walk / run / jump | as tuned in `src/game/player.rs` | identical |
| Steering in the air | `AIR_ACCEL` = 1000, `AIR_TURN_ACCEL` = 1800 px/s² | `LOLA_AIR_ACCEL` = 1400, `LOLA_AIR_TURN_ACCEL` = 2600 px/s² |
| In the air | bounce, slam | wall rebound, dash |
| Ability | none | dash, and a cat |

**Lola** is Nico's sister: same box (22x30 px), same speeds and jumps on the ground, a
different palette. They differ by what they can do with speed: she keeps it (a dash, a
rebound off walls), he turns a heavy fall into height.

## Dash (Lola only)

Key: **C** (Nico has no dash key; C was unbound in `src/render/input.rs`).
Read as an edge: `Input::dash_pressed`, true for one step. Nico ignores it.

| Number | Value |
|---|---|
| Duration | `DASH_TICKS` = 24 ticks (0.2 s at 120 Hz) |
| Speed | `DASH_SPEED` = 480 px/s, always in the facing direction at the press (held keys do not steer) |
| Distance | `DASH_DISTANCE` = 96 px (3 tiles) when unobstructed |
| Cooldown | `DASH_COOLDOWN_TICKS` = 60 ticks (0.5 s), counted from the end of a dash, whatever ended it |
| In the air | yes, any number of times, limited only by the cooldown (no air-dash limit) |

Rules, in step order:

- **Start**: needs a living player, not stunned, no dash running, cooldown 0.
  Emits `GameEvent::DashStarted { x, y, facing_right }` (player centre).
- **Gravity**: none while dashing; vertical speed is held at 0, so an air dash is
  flat. Jump-held and coyote state are untouched; a jump press during a dash is
  buffered by the normal jump buffer and not acted on until the dash ends.
- **Horizontal speed**: forced to `DASH_SPEED`, or kept if the hero was already
  faster that way; walk/run input and acceleration are ignored. At the end the
  hero keeps that speed, and vertical speed stays 0. Above `RUN_SPEED` the excess
  then decays while the direction is held, at `OVERSPEED_DECEL` or at the rate of
  letting go where that is gentler (in the air, on ice), so a jump in the first
  moments goes further than a running one. Letting go on the ground brakes as
  from any speed, and never loses less than holding on.
- **Ends early** (cooldown starts at once, `DashEnded` is emitted once at the
  centre): hitting a wall, being hurt (knockback then applies as normal), or
  dying. Losing a life also clears the cooldown on respawn.
- **Stunned**: a press during hurt stun is ignored, not buffered.
- **Press during a dash or during cooldown**: ignored, not buffered. The player
  presses again after the cooldown.
- Not invulnerable while dashing: enemies and spikes hurt as usual. A dash is
  flat, so it cannot stomp.
- Paused / other screens: no step runs, so nothing changes.

## The wall rebound (Lola only)

Jump in the air against a wall: up at `REBOUND_SPEED` = 640 px/s (3 tiles with jump
held), and away at a run, or at the speed she met the wall with if that was higher.
A dash into a wall comes back as a dash's speed.

- The wall counts for `REBOUND_TICKS` = 12 ticks after she leaves it, and her speed for
  as long after she meets it. A jump pressed just before the wall counts too, like one
  pressed before landing.
- Once off a wall on her left and once off a wall on her right, until she stands, stomps
  or takes a spring: two facing walls give two rebounds, and no wall can be climbed.
- Emits `GameEvent::Rebounded`, not `Jumped`.

## The bounce (Nico only)

Jump pressed just before a heavy landing (`BOUNCE_MIN_IMPACT` = 780 px/s, the fall from
a full jump): a jump of 5.4 tiles instead of 4, 6 at a run. The height does not depend on the
fall, so bounces chain without growing. Pressed later than the tick after the landing it
is a plain jump.
Emits `GameEvent::Bounced`, not `Jumped`.

## The slam (Nico only)

Key: **Down** or **S**, in the air (`Input::slam_pressed`, an edge: holding it does
nothing more). Straight down at `SLAM_SPEED` = 1100 px/s, the speed along the ground kept,
until he lands, stomps, is hurt or takes a spring.

- Breaks every cracked block he comes down on and goes on through it, unless part of him
  lands on something else. Blocks come back when a life is lost.
- Lands heavily from any height: jump pressed just before gives the bounce, no higher than
  after any heavy landing.
- Emits `GameEvent::SlamStarted`, `BlockBroken` for each block, then `Landed`.

## The launch (both heroes)

A slam that lands within `LAUNCH_REACH` = 72 px of Lola, centre to centre, throws her up at
a spring's speed: about 7 tiles, with her speed along the ground kept. Not through a wall
or a closed gate. Her feet have to be within `LAUNCH_REACH_Y` = 20 px of his
height; a jump pressed up to about 10 ticks too early is taken over. Whoever is played: slam, switch and steer her,
or switch during the slam. A helper who has caught up rests within reach.
Emits `GameEvent::Launched`.

## The cat (Lola only)

Code: `src/game/familiar.rs`. Key: **V** (`Input::familiar_pressed`, an edge).
Part of the simulation, so it is as deterministic as the rest.

| Number | Value |
|---|---|
| Reach | `CAT_REACH` = 224 px (7 tiles) from Lola's centre |
| Coins per trip | `CAT_MAX_COINS` = 5 |
| Cooldown | `CAT_COOLDOWN_TICKS` = 180 ticks (1.5 s), from its return |
| Speed | `CAT_SPEED` = 560 px/s on an errand |
| Kill | `CAT_SCORE` = 100 points, flat |
| Way back | at most `RETURN_TICKS` = 240 ticks (2 s) |

- **Following** replays Lola's own path `FOLLOW_STEPS` (22) moving steps late.
  It therefore jumps where she jumped, and cannot get stuck or need
  pathfinding. When she stops it finishes any jump, then sits at least
  `REST_GAP` (24 px) from her if there is floor to sit on.
- **V, in order**: the nearest enemy ahead of Lola; else the nearest coins on any
  side; else a "?" and no cooldown. Targets need a straight line clear of solid
  tiles; planks do not block it. If the cat has no clear line but Lola does, it
  starts from her side, in a puff.
- **Presses** during an errand or the cooldown are ignored, not buffered. Its
  eyes glow when it is ready.
- **Return**: it runs or bounds back. If the line is blocked or time runs out, it
  vanishes and reappears by Lola.
- **Score**: a kill neither uses nor extends the stomp chain, so a chain of
  stomps stays the better-paid, riskier way. Coins count as usual.
- It cannot be hurt and does not trigger checkpoints or the goal. When Lola
  loses a life it sits, or vanishes if it was in the air, and is back at her
  side when she respawns. At the goal, a cat in the air joins her.
- Events: `CatSent`, `CatStruck`, `CatPuffed`, `CatIdle`.

## Debris

Code: `src/render/debris.rs`, the only user of Rapier. Enemies break into parts,
coins throw bits, and a lost life drops the scarf (five links on hinges). Lola's
dash and the cat's pounce push what lies around. The simulation never reads any
of it: it is drawn, and that is all.

- Rapier sees the level as fixed boxes, one per horizontal run of like tiles.
  Planks are solid from both sides for debris. Spikes are not solid.
- It steps at the simulation's 1/120 s, only while the game is not paused.
- At most `MAX_PIECES` (96); the oldest give way. Pieces fade out after 1.6 to
  5 s, or go when they fall below the level.

## Both heroes

A run is played by a `Party` (`src/game/party.rs`): one hero alone, both with one
player, or both with a player each. Alone, nothing here exists. Down on the title
screen, or `--both`, takes the other hero along; the save keeps the choice.

- **Switch** hands control over on the same tick. Hearts, lives, score and time belong
  to the party, and so does the time after a hit. It is refused while the played hero
  is stunned or dead, with something harmful upon the helper, and while either hero is in
  the air over a pit or spikes: a switch never costs a heart by itself, and is no way out
  of a fall. A hero taken over in a jump goes on with it as if jump were held.
- **The helper** has the same body and physics, and simple rules for keys
  (`party::follow`): walk over, jump at walls and holes, make room. They cannot be hurt
  and take nothing. After `HELPER_PATIENCE` ticks (1.5 s) neither near nor walking
  up, hopping at a wall for one, or after a fall, they are back where the played hero stands.
- **Wait** keeps the helper where they are, however far the other goes, until the next
  press or a lost life.
- **The cat** stays with Lola, and only answers whoever plays her.

### Two players

A third choice on the title screen, or `--two-players`. The first player has the letters and
Shift, the second the arrows and the keys on the right (`README.md` has the table).
The camera looks at the middle of the two, or at the hero who is away from the plate when one holds it
for the other.

Each hero stomps, collects, takes checkpoints and exits. Hearts, lives, score and time are shared.

- **A hit** costs one heart and spares both heroes for the time after it.
- **A fall** costs a heart, not the life, and brings the hero back where the other last
  stood on the level itself, or to the checkpoint if that floor is gone.
- **The distance:** standing further than `TETHER_X` (16 tiles) or `TETHER_Y` (8) from
  the first player's hero, the second's is brought back beside them, free of charge, once the first
  stands. Not while somebody holds a plate.
- **Opponents** go for the nearest hero, the first player's on a tie; a boss for one in its arena.
- On one and the same tick, what the first player's hero meets counts first.
