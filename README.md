# NicoloBros

An original 2D side-scrolling platformer in Rust. You play Nico, a small hero
in a teal hooded coat and an orange scarf, or his sister Lola and her black
cat. Walk a map through three worlds of four levels each: a meadow, dark
caverns and a slippery glacier. Each world ends with a boss and hides a secret
exit that leads to a star level. Progress is saved.

Everything on screen is pixel art drawn from ASCII maps in the source, and
every sound is chip-tune music and effects written for the game and rendered by
[Sonomorph](https://github.com/chussenot/sonomorph). The game uses no
third-party art or audio assets.

| | | |
|:---:|:---:|:---:|
| ![The title screen](docs/img/title.png) | ![The map of the first world, with a path open to the star](docs/img/map.png) | ![The start of level 1-1](docs/img/play.png) |
| **Title screen** | **World map** | **The Green Meadow** |
| ![Planks beside a wall of violet rock](docs/img/caverns.png) | ![Nico jumps over a hedgehog on snow and ice](docs/img/glacier.png) | ![The level-clear tally](docs/img/level-clear.png) |
| **The Hollow Caverns** | **The Silent Glacier** | **Level clear** |
| ![The beetle king, one hit from defeat](docs/img/boss-beetle.png) | ![The bat queen](docs/img/boss-bat.png) | ![Nico, on his last heart, jumps over the king of spines](docs/img/boss-spines.png) |
| **The beetle king** | **The bat queen** | **The king of spines** |

Every image is a real frame from the release build, rendered headless under
Xvfb. The gameplay frames come from `--autoplay`, where the bot that the tests
use to prove every level can be finished plays it. Each frame advances the game
exactly 1/60 s, so `scripts/screenshots.sh` regenerates the same images
byte for byte.

- Window and input: [macroquad](https://github.com/not-fl3/macroquad) 0.4,
  with its own audio backend switched off.
- Debris physics: [Rapier](https://github.com/dimforge/rapier) 0.36, for the
  pieces of enemies, coins and scarves only. It never touches gameplay.
- Sound: Sonomorph's chip8 engine, pinned by revision in `Cargo.toml`.

**The music plays along with you.** Stand still and only the bass is left; run
and the drums join in; a streak of coins and stomps adds sparkle, and each one
plays a note in the chord of the moment, on the beat. Trouble nearby brings a
low pulse, a hit muffles everything, a lost life stops the tape. Coins and
lights swell on the beat in return.
[How it works](docs/audio.md#the-music-follows-the-play).

## How to play

Walk the map to a level, press Enter, and reach its goal pole. That opens the
path onward. The third level of each world has a boss, and its goal stays shut
until the boss is beaten: stomp it three times.

Three levels have a **second way out**, behind a wall that is not one. It opens
the path to the world's star: one more life, and a shortcut to the next world.

| Rule | Value |
|---|---|
| Lives | 3, kept from level to level. A pit, running out of time, or a hit on your last heart costs one. |
| Hearts | 2 per life. An enemy or spikes cost one heart and give a moment of invulnerability (Nico blinks). |
| Timer | 300 seconds, 180 or 200 in the star levels, refilled every time you respawn. |
| Coin | 50 points. |
| Stomp | Land on an enemy from above: 100 points, doubling for each further stomp before you touch the ground, up to 6400. |
| Checkpoint | Touch the flag and it rises; after losing a life you come back there. |
| Goal | Every second left on the timer is worth 10 points. |
| Boss | Three stomps, 5000 points. |
| Star | The first time you clear one: one more life. |
| Game over | Back to the map with 3 lives and no points. Open paths stay open. |

Jumps respond to how long you hold the button: tap for a short hop, hold to go
higher. Running jumps go a little higher than standing ones. Hold jump as you
stomp an enemy to bounce higher. A jump still works for a moment after you walk
off a ledge, and a jump pressed just before landing happens when you land.

Lola jumps off walls: once on each side before she lands. Nico, pressing jump just
as he comes down from a full jump, bounces higher; Down in the air slams him to the
ground, through cracked blocks, and throws up Lola if she stands beside him.

Hedgehogs cannot be stomped: jump over them, or send Lola's cat. Ice is
slippery: turn early.

Progress and the best score are saved on the map and at the end of each level.
[docs/worlds.md](docs/worlds.md#the-save) says where.

### Fate run

**R** on the title screen starts a run: ten stages through rooms made by hand, in an order drawn
from a seed. At a fork, a sign over each exit says what waits behind it: an encounter, a reward, a
rest... Hearts are full again in each room; lives, score and coins go on, and the last life ends the
run. Opponents learn how you meet their attacks, and a boss waits at the end.

The game remembers the lives you lose in runs. After three, the boss of a run started with **R** is
your nemesis: it has a name, a crest, and up to three traits it got from how you fell. Beat it, and
it forgets. Runs that others can play too, of the day or from a seed, have none.

**T** starts the run of the day, the same for everybody who plays with the same heroes. The
summary shows the seed: `--run --seed N` plays the same rooms again. A run never touches the campaign.

### Fate in the campaign

`--fate` plays the campaign with its options: from the second world, zones that are several things
until somebody looks, Dice and three bets, and in the third opponents who learn. Without it the
campaign leaves nothing to chance.

### Characters

Pick on the title screen with Left / Right (or A / D), then press Enter.

- **Nico**, the default: the original hero.
- **Lola**: Nico's sister, a recolour that walks, runs and jumps identically,
  and steers better in the air.
  Her extra is a **dash** on **C**: 0.2 s at 480 px/s (three tiles) in the
  way she faces, flat even in the air, then a 0.5 s cooldown. A wall or a hit
  ends it early. Nico ignores C.
  She is also followed everywhere by her **black cat**. **V** sends it up to
  seven tiles: it pounces on the nearest enemy ahead (100 points), or with none
  in reach brings back up to five coins. Its eyes glow when it is ready; it
  rests 1.5 s between errands. Details: [docs/characters.md](docs/characters.md).

- **Both** (Down on the title screen): you play one, the other follows and cannot be
  hurt. Q changes places, E tells the other to wait there. The HUD shows who Q would
  give you, and if they wait; it is dim while a switch is refused, for instance with
  danger upon them or either of you over a pit.
- **Two players** (Down again, or `--two-players`): a hero each, on one keyboard. Hearts
  and lives are shared. A fall costs a heart, and the one who gets too far ahead or behind
  comes back beside the other.

![Lola jumps while her cat sweeps up three coins on the ground](docs/img/cat.png)

![Lola mid-dash, with her trail](docs/img/dash.png)

(The dash picture is from an earlier build: the bot no longer dashes there.)

### Controls

| Action | Keys |
|---|---|
| Move | Left / Right arrows, or A / D |
| Walk the map | Arrows, or W A S D |
| Enter a level (map) | Enter, Space or Z |
| Leave a level (paused) | Backspace |
| Jump (hold for higher) | Space, Z, W or Up |
| Run (hold) | Left or right Shift, or X |
| Dash (Lola only) | C |
| Slam, in the air (Nico only) | Down or S |
| Send the cat (Lola only) | V |
| Play the other hero (both heroes) | Q or Tab |
| Other hero: wait there, or come (both heroes) | E |
| Shake: draw the zones of chance again, for coins | R |
| Fate run, run of the day (title) | R, T |
| Choose character (title) | Left / Right arrows, or A / D |
| One hero, both, or two players (title) | Down / Up arrows, or S / W |
| Start / confirm | Enter (or keypad Enter) |
| Pause / resume | Esc or P (Enter also resumes) |
| Mute / unmute | M |
| Calmer effects, or all of them | F |
| Volume down / up | `-` and `=` (or keypad `-` and `+`), in steps of 10% |

With two players, in a level, the keyboard is split:

| Action | First player | Second player |
|---|---|---|
| Move | A / D | Left / Right arrows |
| Jump | W, Z or Space | Up |
| Run | Left Shift or X | Right Shift |
| Slam (Nico) | S | Down |
| Dash (Lola) | C | Right Ctrl or `.` |
| Cat (Lola) | V | `/` or `,` |

On each screen:

| Screen | Enter | Esc | P |
|---|---|---|---|
| Title | to the map | quit the game | — |
| Map | enter the level | back to the title | — |
| Playing | — | pause | pause |
| Paused | resume | resume | resume |
| Level clear | back to the map | back to the map | back to the map |
| Game over | try the level again | back to the map | back to the map |

**F**, or `--calm` at the start, turns off what can be hard on the eyes: the
shaking, flashes, shock waves, colour fringes and the pulsing red edge. The
brief slow-down on impacts stays.

Volume starts at 80% and is not saved between runs. The HUD shows the score,
coins, lives, hearts and time on the top bar, and on the right the sound state:
`MUTE`, or `NO SOUND` when there is no audio device, and the volume as five
bars.

## Build and run

You need:

- Rust 1.90 or newer (`rust-version` in `Cargo.toml`).
- A C compiler. Sonomorph's chip8 engine is C. `build.rs` compiles it and runs
  it at build time to render the sounds. The game binary itself runs no C.
- On Linux, for the default `audio` feature: the ALSA development files and
  `pkg-config`.
- On Linux, to open the window: the X11 and OpenGL libraries (libX11, libXi,
  libGL). macroquad loads them when the window opens, so they are needed at run
  time rather than to build. Any desktop install already has them.

On Debian or Ubuntu:

```sh
sudo apt-get install build-essential pkg-config libasound2-dev \
    libx11-6 libxi6 libgl1
```

Then:

```sh
cargo run --release
```

The first build fetches Sonomorph from GitHub at the pinned revision.

To build without sound, and without the ALSA dependency, use
`cargo run --release --no-default-features`. The sounds are still rendered and
embedded, and the tests still exercise them; nothing is played. The game also
plays silent when the default build finds no audio device. In that case it
prints one line to stderr (on Linux, after ALSA's own error lines) and the HUD
shows `NO SOUND`.

### Command-line flags

`nicolo_bros --help` prints them all.

| Flag | What it does |
|---|---|
| `--mute` | Never open an audio device: no sound at all, and the HUD shows `MUTE`. |
| `--start` | Begin in level 1-1 instead of on the title. |
| `--map` | Begin on the world map. |
| `--level W-L` | Begin in this level, open or not: `1-2`, `3-star`. |
| `--run` | Begin a fate run; with `--seed N`, that run. |
| `--daily` | Begin the fate run of the day. |
| `--fate` | Play the campaign with chance and opponents who learn, where it has them. |
| `--new-game` | Start the campaign over. How fate runs went is kept. |
| `--save PATH` | Use this save file instead of the usual one. |
| `--autoplay` | A built-in bot plays level 1-1, or the one `--level` names, starting at once: a demo to watch, and the source of the screenshots above. Start, pause and the sound keys still work; the movement keys are ignored. |
| `--character NAME` | Play as `nico` (default) or `lola`, case-insensitive. The title screen still lets you change it. |
| `--both` | The other hero comes along, as the title screen's Down key does. |
| `--frames N` | Quit after `N` frames. Each frame advances the game exactly 1/60 s, whatever the real frame time, so a run is reproducible. |
| `--screenshot PATH` | With `--frames`: save the last frame as a PNG. The path is checked before the window opens. |
| `--record DIR` | With `--frames`: save every frame as a PNG, and the sound as `sound.wav`, in this folder. No sound card needed; `scripts/trailer.sh` makes a video of it. |
| `--playtest NAME` | Record what you play, whole, in `docs/phase-8/sessions/NAME.session`. **G** marks a moment as good, **B** as bad. Launched again with the same name, the game adds to it. |
| `--ask QUESTION` | With `--playtest`: ask this in the terminal about that session, instead of playing. Up to four times. |
| `--report FILE` | Say what happened in a recorded session: times, losses and their causes, moves never used, marks, answers, slow frames. |
| `--clip FILE --at PART/STEP` | Show a recorded session again, from 5 s before a moment of its report (`2/480`). Esc ends it. With `--frames` and `--record`, or `scripts/trailer.sh`, it is a video. |
| `--calm` | No shaking, flashing or bending of the picture (**F** in the game). |
| `-h`, `--help` | Print the help. |

Flags also accept `--flag=value`. With `--start`, `--level`, `--autoplay`
or `--frames`, the usual save is neither read nor written. An unknown flag, a missing or invalid value,
or an unwritable screenshot path prints the reason and the usage, then exits
with status 2.

With `xvfb-run`, the last two flags take headless screenshots, for example in
CI:

```sh
xvfb-run -a -s "-screen 0 1280x720x24" \
    cargo run --release -- --mute --start --frames 240 --screenshot play.png
```

`scripts/screenshots.sh` renders the README's gallery this way, into
`docs/img/`.

## Tests

```sh
cargo test                        # with the audio feature (the default)
cargo test --no-default-features  # without it
```

Neither needs a window or an audio device. The tests drive:

- the simulation headless, including scripted runs;
- **every level of every world**: a bot finishes it with both characters, and by
  its secret exit if it has one, and a separate check proves that a walking
  player can reach the goal and every coin;
- the map, the journey across it, and the save file;
- every sound cue, and the sound director against the real mix: layers, notes on
  the beat and in the chord, and no clicks;
- the frontend's pure parts against a real `Game`: the camera, the fixed
  timestep, input edges, the command-line parser, visual feedback, the pixel
  maps and the font, and the screen flow from title to victory and game over.

### Determinism

The simulation steps at a fixed 1/120 s and `Game::step` takes no clock, no
frame time and no randomness, so the same inputs give the same game.
[docs/simulation.md](docs/simulation.md) is the contract. What the tests check:

- Two lockstep autopilot runs of level 1-2 are equal on every tick (screen,
  events and world), even when one run is slowed by 2 ms on every 7th tick.
- The autopilot finishes level 1-2 at tick 3950 (32.9 s of the 300 s clock),
  and a test bounds that at 4750 ticks. The bound is a chosen value, not a
  measurement.

Not checked: lockstep runs of the other levels, and that a slowed run fails the
tick budget.

## Architecture

The crate is split so the parts that decide what happens can be tested without
a window or an audio device.

| Part | Where | What it does |
|---|---|---|
| Worlds | `worlds/` | Names, rules, maps and levels, as text. Embedded by `build.rs`. [docs/worlds.md](docs/worlds.md) is the guide to adding more. |
| Simulation | `src/game/` | Physics, levels, player, enemies, bosses, the map, score and screens. Pure Rust and deterministic: no macroquad, no Sonomorph, no clock, no randomness. `Game::step` advances exactly one tick of 1/120 s. |
| Events | `src/events.rs` | The contract between the simulation and everything that reacts to it: the simulation pushes `GameEvent`s (jumped, landed, coin, stomp, hurt, died, checkpoint, boss, map, level complete, game over) and reports a `Screen`. |
| Mood | `src/mood.rs` | Reads the world into seven numbers (pace, streak, flight, danger...) that the music and the picture both follow. |
| Audio | `src/audio/` | Maps events and screens to Sonomorph commands, and plays them. See [Audio architecture](#audio-architecture). |
| Render | `src/render/` | The macroquad frontend: camera, sprites, tiles, parallax background, lights and shader, particles, Rapier debris, HUD, menus, input and the frame clock. It only reads the simulation. |
| Main | `src/main.rs` | Parses the flags, opens the 1280×720 window and runs the frame loop. |

Each frame, `main.rs` reads the keyboard, then `render::app::App::update`:

1. Latches key presses until a simulation step consumes them. A press made on
   a frame that runs no step is not lost, and it reaches exactly one step.
2. Runs `Game::step` as many times as the elapsed time allows: a fixed-timestep
   accumulator at 1/120 s, with a frame's time clamped to 0.25 s so a stall
   does not turn into a burst of catch-up steps. An impact or a great moment
   slows the time handed over for an instant (`feel.rs`); the steps themselves
   never change.
3. Drains the game's events once. Each event goes to `Audio::on_event` and to
   the visual feedback (particles, score popups, screen flashes, camera shake,
   the checkpoint flag rising). Then the frontend calls `Audio::on_screen` and
   `Audio::set_view`, which tells the mixer where the camera is so positioned
   sounds can be panned.

Then `App::draw` renders:

- the sky gradient, with clouds, far mountains and near hills in parallax;
- the tiles in view, and only those;
- the debris, then the coins, flags, goal pole, enemies, cat and player, then
  the particles in the air. All this goes to a texture, which one shader puts
  on the screen with the lights, the glow, the shock waves and the colours of
  the mood (`stage.rs`). If the driver refuses the shader, the level is drawn
  plainly;
- the particles and popups, the HUD and the overlay for the current screen.

The camera follows the player's feet with a dead zone and smoothing, clamped to
the level. Its logic is pure and unit-tested. The world is drawn at 480 world
pixels of height whatever the window size, so at 720p one art pixel is three
screen pixels. All sprites and the 5×7 pixel font are textures built from
ASCII maps (`src/render/art.rs`, `src/render/font.rs`) and drawn with nearest
filtering.

## Audio architecture

[docs/audio.md](docs/audio.md) is the full reference: the integration choice,
every cue with its measurements, and how the director decides what plays.
In short:

- **One engine.** Every sound, music and effects, comes from Sonomorph's chip8
  engine. The game has no synthesizer of its own, and macroquad's audio backend is
  not linked.
- **Scores are text.** `audio/music/*.abc` (eight tracks: title, map,
  three worlds, boss, level clear, game over) and `audio/sfx/*.abc` (fourteen
  effects) are ABC scores in
  Sonomorph's chip8 dialect, all written for this game.
- **Rendered at build time.** `build.rs` renders each score with
  `sonomorph::chip8::render_file` at 22,050 Hz, using the `render` feature of
  the build-dependency, which compiles the C engine. Looping music keeps its
  exact length, and is rendered once a layer (bass, drums, tune, sparkle,
  danger). Effects and stingers have their trailing silence trimmed.
  Everything is encoded to 8-bit mu-law in `OUT_DIR`. A score that fails to
  render, or renders only silence, fails the build.
- **Embedded.** `src/audio/cue.rs` names the twenty-three cues and embeds the
  rendered bytes with `include_bytes!`. The game binary carries the audio and
  runs no C.
- **Mixed on its own thread.** With the `audio` feature, `Audio` opens a
  `sonomorph::output::Device`. Our `Band` runs on the audio device's callback
  thread, through cpal: Sonomorph's mixer plays the effects and stingers and
  says which loop is on, and `Band` mixes that loop's layers live. The game sends commands
  over a bounded channel, so nothing on the render thread blocks.
- **The Director decides.** `src/audio/director.rs` is pure and deterministic.
  It maps each `GameEvent` to an effect with its gain, pitch and pan: repeated
  jumps vary slightly in pitch, and stomps in one chain climb. It maps each
  `Screen` to music: a title loop, a map loop, a loop per world and one for bosses, which dip while paused, and a
  stinger for level clear and for game over. It sends a command only when
  something changes.
- **Volume and mute.** `M`, `-` and `=` call `toggle_mute` and `set_volume`.
  Sonomorph eases every volume change, so a change never clicks. Muting
  remembers the level to restore.
- **Silent fallback.** If no audio device opens, `Audio::new` prints one line
  and every call is accepted and dropped; the game plays on. A
  `--no-default-features` build has no audio output at all. `--mute` uses
  `Audio::silent`, which never opens a device.

### Regenerating the sounds

1. Edit a score under `audio/` (`audio/music/*.abc` or `audio/sfx/*.abc`).
2. Run `cargo build` (or `cargo run`). `build.rs` declares
   `cargo:rerun-if-changed` on itself, on each score and on both directories,
   so changing, adding or removing a score re-renders the sounds. Nothing else
   is needed.
3. Run `cargo test`. It checks every cue still fits its budget: it is audible
   and below full scale, effects are short, stingers last 2 to 4 seconds, and
   loops keep their bar length and wrap without a click.

To listen to or measure one score outside the game, use Sonomorph's
`sonomorph-render` from a checkout of Sonomorph at the pinned revision.
`--measure` prints the length, peak, RMS and, for a loop, the size of the
jump at the seam. [docs/audio.md](docs/audio.md#changing-a-sound) has the
exact commands, the steps to add a new sound, and what the chip8 dialect
expects of a score.

### Sonomorph limitations

[docs/audio.md](docs/audio.md#sonomorph-limitations-encountered) records what
was found at the pinned revision. None was worked around by replacing
Sonomorph.

1. `wave=sine` is accepted but renders a square wave, without warning. The
   scores use triangle for soft tones.
2. A non-looping score's render stops at its last written step, cutting off
   any release or echo after it. Effects end with rests sized for their tails.
3. A new mixer starts at full volume and eases to the first volume it is given,
   so a saved volume of zero can let a fraction of a second through. Mute is
   not bit-exact silence until the easing settles.
4. Asking for the track that is already playing restarts it while a sound
   that holds the music is playing. The director never repeats a music
   request.
5. One effect cannot be stopped on its own. That is why the death sound holds
   the music: the game-over stinger can then fade it.
6. The mixer has no clock or scheduling: it plays what it is told, now. `Band`
   counts the beats around it.
7. On a machine without a sound card, ALSA prints its own error lines before
   Sonomorph reports the failure. The game then plays silent.
8. Some edges of the ABC dialect are only in the engine's C source: one
   accidental per note, a 1 KB line buffer, at most three notes in a chord, and
   how instrument settings merge.

## Project layout

```
Cargo.toml          macroquad (no audio backend); Sonomorph, twice: runtime and build-time
build.rs            renders audio/**/*.abc to mu-law and embeds worlds/ at build time
audio/
  music/            title, map, level, caverns, glacier, boss, level_clear,
                    game_over (.abc)
  sfx/              jump, dash, land, coin, stomp, hurt, die, checkpoint,
                    meow, swipe, boss_hit, boss_down, pluck, chime (.abc)
worlds/             one folder per world: world.toml, map.txt, levels
docs/
  audio.md          the audio reference
  worlds.md         how to add levels and worlds
  img/              the README's screenshots (scripts/screenshots.sh)
scripts/
  screenshots.sh    renders docs/img/ headless under Xvfb
  playtest.sh       a session of play: recorded, asked about, reported, and sent
  trailer.sh        records a run, picture and sound, to a video
  demo-save.toml    the progress shown on its map
src/
  lib.rs            the library: game, events, audio
  events.rs         GameEvent and Screen: what the simulation reports
  mood.rs           what the moment feels like, for the music and the picture
  playtest/         records what somebody plays, and plays it again
  game/             the simulation
    mod.rs          Game: screens, step, events, high score
    world.rs        one session: rules, score, lives, hearts, timer
    player.rs       movement, jumping, damage, animation state
    enemy.rs        beetle, jelly, bat and hedgehog
    boss.rs         the three bosses
    campaign.rs     reads the worlds
    overworld.rs    a world's map: places and paths
    journey.rs      where the hero is on it, and the progress
    familiar.rs     Lola's cat
    level.rs        tile map parser
    physics.rs      boxes and tile collision
    autopilot.rs    the bot behind --autoplay and the level-completion tests
    tests/          scripted runs, every level, the journey
  audio/
    mod.rs          Audio: the device, volume, mute, silent fallback
    cue.rs          the twenty-three embedded cues
    score.rs        a loop's tempo, chords and layers
    band.rs         the live mix, on the audio thread
    director.rs     events and screens to mixer commands
    tests.rs        cue budgets and director behaviour
  main.rs           the binary: flags, window, frame loop
  render/           the macroquad frontend
    app.rs          App: update (steps, events, audio, camera) and draw
    cli.rs          command-line flags
    input.rs        keys, and edges that reach exactly one step
    timestep.rs     fixed-timestep accumulator
    camera.rs       dead zone, smoothing, clamping; world-to-screen view
    palette.rs      colours, and the character each art map uses for them
    pixmap.rs       ASCII map to RGBA pixels
    art.rs          every sprite and tile, as ASCII maps
    world_art.rs    the same for the worlds: new monsters, bosses, the map
    sprites.rs      textures and drawing with nearest filtering
    font.rs, text.rs  the 5×7 pixel font
    background.rs   sky gradient, clouds and parallax layers
    tiles.rs        the level's tiles, culled to the view
    entities.rs     coins, flags, goal, enemies, bosses, cat and player
    overworld.rs    the world map
    particles.rs    particles, popups, flashes, shake
    feel.rs         hit-stop, slow motion, squash, trails, shock waves
    lights.rs       what shines, and how dark it is
    atmosphere.rs   pollen, fireflies and frost in the air
    stage.rs        the render target and the shader
    debris.rs       Rapier: pieces of enemies, coin bits, dropped scarves
    hud.rs          the top bar
    screens.rs      title, level name, pause, level clear and game over
    recorder.rs     --record: a run as pictures and sound
    save.rs         the save file
```
