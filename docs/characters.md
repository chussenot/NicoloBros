# Characters

Two playable characters. Code: `src/game/character.rs`.

| | Nico | Lola |
|---|---|---|
| Look | the original hero | recolour of Nico, same sprites, same size |
| Walk / run / jump | as tuned in `src/game/player.rs` | identical, no differences |
| Ability | none | dash |

**Lola** is Nico's sister: same box (22x30 px), same feel, a different palette
(the art bead picks the colours). Her one trick is a short horizontal dash,
which lets her cross a three-tile gap or shave a jump.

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
- **Horizontal speed**: forced to `DASH_SPEED`; walk/run input and
  acceleration are ignored. At the end the speed becomes `RUN_SPEED` in the same
  direction (the dash does not carry its full speed out), vertical speed stays 0.
- **Ends early** (cooldown starts at once, `DashEnded` is emitted once at the
  centre): hitting a wall, being hurt (knockback then applies as normal), or
  dying. Losing a life also clears the cooldown on respawn.
- **Stunned**: a press during hurt stun is ignored, not buffered.
- **Press during a dash or during cooldown**: ignored, not buffered. The player
  presses again after the cooldown.
- Not invulnerable while dashing: enemies and spikes hurt as usual. A dash is
  flat, so it cannot stomp.
- Paused / other screens: no step runs, so nothing changes.

## Contract for the next beads

- `Character` (`Nico` default, `ALL`, `name()`); `Game::character()`;
  `Player::character()`, `Player::is_dashing()`; `PlayerAnim::Dash`.
- `GameEvent::DashStarted`, `GameEvent::DashEnded` (consumers: audio, particles).
- `TitleInfo::character`.
- At this commit all of them are stubs: Nico, never dashing, `Dash` never
  returned, the events never emitted, `dash_pressed` never set by the keyboard.
