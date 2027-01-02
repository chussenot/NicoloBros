# Audio

Every sound in NicoloBros, music and effects, comes from
[Sonomorph](https://github.com/chussenot/sonomorph)'s chip8 engine. The game
has no other audio engine and no synthesizer: it writes scores and Sonomorph
renders them. Sonomorph's mixer plays the effects and says which loop is on;
the game mixes the **layers of that loop** itself, live, so that the music
follows the way you play ([The music follows the play](#the-music-follows-the-play)).

## Sonomorph revision

Sonomorph **0.4.1**, pinned by revision
`4dbf15ac8567a5c4214f3f1d344312dec1bffff1` in `Cargo.toml`, twice:

| Where | Features | What it gives |
|---|---|---|
| `[build-dependencies]` | `render` | `chip8::render_file`, the C engine compiled by `cc`: build.rs renders the scores. Needs a C compiler. |
| `[dependencies]` | none | `chip8::Mixer`, `chip8::Command`, `chip8::Sound`, `chip8::MixerConfig`, `chip8::mulaw`: pure Rust, no device. |
| `[dependencies]`, via the game's `audio` feature (default) | `output` | `output::Device` and `output::Mix`: our own mix, with Sonomorph's mixer in it, on the default device through cpal. On Linux it needs the ALSA headers (`libasound2-dev`). |

With Cargo's edition-2021 resolver the build dependency's `render` never
reaches the game binary: the game ships rendered bytes and runs no C.

## Architecture

```
audio/music/*.abc ─┐                                          (build time)
audio/sfx/*.abc   ─┴─ build.rs: chip8::render_file(path, 22_050)
                        → i16 mono → trim (non-loops only) → chip8::mulaw::encode
                        → OUT_DIR/<name>.ulaw, and for a loop one
                          OUT_DIR/<name>.<layer>.ulaw a layer + scores.rs
                                │ include_bytes!
                                ▼                               (run time)
GameEvent, Screen ──► Director (src/audio/director.rs, pure)
volume, mute, Mood         │ Vec<chip8::Command<Cue>>, Blend, Note
                           ▼
                     Audio (src/audio/mod.rs)
                           │ Device::send: a bounded channel, never blocks
                           ▼
              Band (src/audio/band.rs) on cpal's audio callback thread
              (chip8::Mixer: effects, stingers, which loop plays;
               Band: the loop's layers, filters, tape speed, notes on
               the beat, soft limit) ──► default output device
                           │ Clock: the beat, read by the picture
```

- **Scores** (`audio/`) are ABC text, Sonomorph's chip8 dialect. Each file
  opens with a comment saying what it is for and how it is built.
- **build.rs** renders every `audio/music/*.abc` and `audio/sfx/*.abc` at
  22,050 Hz (`MixerConfig::sample_rate`'s default; a test holds the two equal),
  in parallel, and writes `OUT_DIR/<stem>.ulaw`. A score with `%%loop on`
  keeps its exact length, because its last sample is the loop point. Every
  other score loses the trailing samples within one 8-bit step of zero
  (`|s| <= 256`), so its mixer voice is freed the moment it is inaudible. A
  score that fails to render, or renders only silence, fails the build with
  its path in the message. `cargo:rerun-if-changed` covers build.rs, each
  score and both directories.
- **`Cue`** (`src/audio/cue.rs`) names the twenty-three sounds and implements
  `chip8::Sound`: `pcm` is the embedded bytes, read in place by the mixer;
  `holds_music` is true for the two stingers and for `Die` (see below);
  `priority` keeps rare, meaningful sounds over frequent ones when all 32
  voices are busy.
- **`Director`** (`src/audio/director.rs`) is pure and deterministic: it maps
  `GameEvent`, `Screen`, volume and mute to `chip8::Command`s and remembers
  only what it last asked for. All the sound logic is here, and all of it is
  tested against the real `Band` with no device.
- **`Band`** (`src/audio/band.rs`) is the mix. It holds a `chip8::Mixer` with
  its music gain at zero: the mixer still decides which loop is on, its fades
  and when a stinger holds it, and `Band` plays that loop's layers in its
  place, all from one play head, so they cannot drift apart.
- **`Score`** (`src/audio/score.rs`) is what a loop knows of itself: tempo,
  chords and layers. build.rs writes them from the ABC files.
- **`Audio`** (`src/audio/mod.rs`) is the director plus, with the `audio`
  feature, an optional `sonomorph::output::Device` running the `Band`. Mixing runs on cpal's callback thread,
  never on the render thread; `send` puts a command on a bounded queue (1,024
  places) that the callback drains before each buffer, so it never blocks. If
  there is no device, opening fails, one line on stderr says why, and the
  game plays silent. **The output plays until `Audio` is dropped**: dropping it
  closes the stream and releases the device.

### Feature gating and the silent fallback

| Build | Device | `Audio::is_silent()` | What happens |
|---|---|---|---|
| default (`audio`) | present | `false` | Sound. |
| default (`audio`) | none, or it refuses | `true` | `Audio::new` prints one line and carries on; every call is accepted and dropped. |
| `--no-default-features` | n/a | `true` | No cpal, no `Output`. Cues are still rendered, embedded and tested. |
| any | n/a | `true` | `Audio::silent(settings)` never opens a device: for tests, or a frontend with sound switched off. |

Mute is not silence in this sense: a muted `Audio` with a device still has
one, and `is_muted()` says it is muted.

## Why this integration path

Sonomorph offers three ways to sound a game:

| Path | What it is | For NicoloBros |
|---|---|---|
| **chip8, rendered at build time** (chosen) | ABC scores → `render_file` in build.rs → mu-law bytes embedded → `chip8::Mixer`/`Output` | An 8-bit platformer wants 8-bit sound, and this is the engine BRYX ships. The binary carries about 16.5 MB of audio (a loop is kept once a layer) and no C; renders are deterministic, so the sound is the same on every machine; the run-time half is pure Rust and tests headless; re-rendering all eleven scores and relinking takes under two seconds in a debug build. |
| Advanced engine (studio), rendered at build time | `.score` files → `advanced::render_score` (`render-advanced`) → QOA stereo at 48 kHz → `advanced::Mixer` | Orchestral and band instruments, samples, buses, reverbs: the wrong palette for this game, and its renders are seconds per score and megabytes per minute. Worth it for a game that wants a produced soundtrack. |
| Live play | `advanced::LiveOutput` (`render-advanced` + `output`) plays the studio on the device as notes are due; `chip8::JamSession` (`jam`) renders seeded variations at run time | Puts the C engine and its CPU cost in the game binary and on the audio path, to buy music whose very notes change. The music here does change as it plays, but by mixing layers rendered at build time and by single notes pitched into the chord: the same freedom where the game needs it, for five table look-ups a sample. |

## How the game sounds

### Music follows the screen

The frontend calls `Audio::on_screen(game.screen())` every frame. The
director sends a command only when the wanted track or level changes, so a
held screen costs nothing and no loop is ever restarted by repetition.

| Screen | Music |
|---|---|
| `Title` | `title` loop, level 1. |
| `Map` | `map` loop, level 1. |
| `Playing` | the loop of the level's theme, level 1: `level` (meadow), `caverns` or `glacier`; `boss` while a boss fight is on. |
| `Paused` | the same loop, muffled and eased to `PAUSED_MUSIC_LEVEL` (0.3); resuming eases it back, no restart. |
| `LevelComplete` | the music fades out and the `level_clear` stinger plays (once); silence after it. |
| `GameOver` | the music fades out and the `game_over` stinger plays (once); silence after it. |

- The frontend says which loop a level wants with `Audio::on_tune(tune)`, every
  frame, before `on_screen`.
- A stinger plays once per ending, whether the game reports the ending as an
  event (`GameEvent::LevelComplete`, `GameEvent::GameOver`), as a screen, or
  both, in either order.
- Entering `Title`, or `Playing` from anywhere but `Paused`, sends
  `Command::CutHeld` first: a stinger the player has skipped fades in 80 ms
  instead of making the next track wait for it.
- Sonomorph crossfades loops over 1.2 s and holds a new track while a
  stinger sounds.

### The music follows the play

Each frame the frontend reads the world into a `Mood` (`src/mood.rs`): seven
numbers from 0 to 1. The director turns it into a `Blend` (how loud each layer
is, how open the sound, how fast the tape), and sends it when it has changed
enough to hear.

Every loop is cut into five layers by its voices:

| Layer | Holds | Heard |
|---|---|---|
| `base` | bass and harmony | always |
| `groove` | drums | with the hero's speed: none standing, all at a run; never under 80% in a boss fight |
| `lead` | the tune | 40% standing, full from half speed |
| `spark` | running sixteenths | on a streak: coins, stomps and dashes in a row |
| `danger` | a low, insisting root and semitone | as an enemy or the boss comes near; half as loud at most as a hero comes within ten tiles of seeing a zone of chance |

`base` + `groove` + `lead` is the loop as it was written. And over the layers:

| You | The music |
|---|---|
| fly | loses its bass, and lands with it |
| take a hit | goes muffled, as ringing ears, and clears in about a second |
| are on your last heart | stays a little dull |
| lose a life | slows like a stopped tape |
| have under 30 s left | speeds up |
| stroll on the map | the drums walk with you |

**You play notes too.** A jump, a coin, a stomp, a dash or the cat's pounce
adds a note to the music: a pluck for Nico, a chime for Lola. It waits for the
next sixteenth (or sounds at once if it is less than 30% of one late), and it is
taken from the chord of the bar, so it is never wrong. Each deed in a row climbs
a step of the chord; 1.6 s without one, or a hit, and the climb starts over. The
effect itself still sounds at once: only the note waits.

**Moves in a row are a rhythm.** A spring, a wall jump, Nico's bounce and a launch each play two
notes, an eighth apart. In a chain, every one starts a step higher up the chord, wherever the
streak has got to, until the top.

**A doubt resolves.** When a zone is decided, three chimes walk down the chord to its root, as
the `danger` layer lets go. Zones decided in the same frame sound as one.

**The nemesis has a motif** (`audio/sfx/grudge.abc`), heard once, as you enter its room. It leans on the
tritone of the boss loop and does not resolve.

**The picture hears the music.** `Audio::beat` gives the place in the music, in
beats. Coins, lights and the goal swell on it.

Layer changes land on an eighth and are eased; filters, speed and volume glide.
A test moves everything at once and holds that nothing clicks.

### Effects follow the events

`Audio::on_event(&event)` for each event, once.

| Event | Cue | Gain | Pitch | Pan | Ducks the music |
|---|---|---|---|---|---|
| `Jumped` | `jump` | 0.5 | cycles 1.0, 1.018, 0.988, 1.009 (under a third of a semitone) so repeated jumps do not machine-gun | centre | no |
| `Landed { speed }` | `land` | silent under `LAND_MIN_SPEED` (180 px/s); 0.3 rising to 0.75 at `LAND_HEAVY_SPEED` (900 px/s) | 1.05 falling to 0.93: heavier is lower | centre | no |
| `CoinCollected { x, .. }` | `coin` | 0.55 | 1.0 | with `x` | no |
| `EnemyStomped { x, .. }` | `stomp` | 0.8 | a whole tone higher for each stomp since that player last landed, up to five steps | with `x` | no |
| `Rebounded { x, .. }` | `jump` | 0.5 | 1.2 | with `x` | no |
| `Bounced { x, .. }` | `jump` | 0.7 | 0.85 | with `x` | no |
| `SlamStarted { x, .. }` | `dash` | 0.55 | 0.7 | with `x` | no |
| `BlockBroken { x, .. }` | `stomp` | 0.8 | 0.6: something gives way | with `x` | no |
| `GateMoved { x, open, .. }` | `stomp` | 0.8 of a stomp | 0.8 opening, 0.5 closing: iron on stone | with `x` | no |
| `HeroSwitched` | `dash` | 0.6 of a dash | 1.5: a short, high breath | centre | no |
| `Launched { x, .. }` | `jump` | 0.7 | 0.7: as a spring | with `x` | no |
| `Sprung { x, .. }` | `jump` | 0.7 | 0.7: a bigger coil | with `x` | no |
| `DashStarted { x, .. }` | `dash` | 0.55 | 1.0 | with `x` | no |
| `DashEnded` | none (a visual puff only) | | | | |
| `CatSent { x, .. }` | `meow` | 0.5 | 1.0 | with `x` | no |
| `CatStruck { x, .. }` | `swipe` | 0.7 | 1.0: it is not part of the stomp combo | with `x` | no |
| `CatPuffed`, `CatIdle` | none (visual only) | | | | |
| `PlayerHurt` | `hurt` | 0.7 | 1.0 | centre | 0.25 s |
| `PlayerDied` | `die` | 0.8 | 1.0 | centre | its length |
| `CheckpointReached { x, .. }` | `checkpoint` | 0.65 | 1.0 | with `x` | 0.4 s |
| `BossWoke { x, .. }` | `boss_hit` | `BOSS_GAIN` | 0.6: a growl | with `x` | no |
| `BossHit { x, .. }` | `boss_hit` | `BOSS_GAIN` | 1.0 | with `x` | no |
| `BossDefeated { x, .. }` | `boss_down` | `BOSS_GAIN` | 1.0 | with `x` | `BOSS_DUCK` |
| `MapMoved` | `jump` | `MAP_GAIN` | 1.2 | centre | no |
| `PathOpened` | `checkpoint` | 0.65 | 1.0 | centre | no |
| `LevelComplete` | `level_clear` (stinger) | 0.85 | 1.0 | centre | its length |
| `GameOver` | `game_over` (stinger) | 0.85 | 1.0 | centre | its length |

- `SecondPlayer(true)` and `SecondPlayer(false)` stand around what the second of two
  players did. They make no sound: each player's stomps climb on their own.
- Every variation is deterministic: the same events in the same order give the
  same commands.
- **Panning** needs to know where the camera is: `Audio::set_view(center_x,
  half_width)` in world pixels, every frame or whenever it moves. Without it,
  positioned sounds play centred. A sound at the edge of the view is panned
  `PAN_WIDTH` (0.6), never hard left or right.
- **The last life.** `die` holds the music, so that when the game-over
  stinger arrives after it, its `CutHeld` fades the death out instead of
  playing over it; and a `PlayerDied` that arrives after the game over (or
  while the screen is `GameOver`) is not played. With lives left nothing asks
  for new music while `die` sounds, so holding costs nothing.

### Volume and mute

`set_volume(v)` clamps to 0..1 and ignores NaN; `toggle_mute`/`set_muted`
send `Command::Volume(0)` and remember the level, which `set_volume` may
change while muted and unmute restores. Sonomorph eases every volume change
over a fraction of a second, before its soft limiter, so a slider never steps
or clicks, and the music keeps its place while muted. `Audio::settings()`
returns both, to save them.

### Calling it from the frontend

```rust
let mut audio = Audio::new(AudioSettings::default());   // once
// every frame:
audio.set_view(camera_center_x, screen_width_in_world_px / 2.0); // optional
audio.on_tune(Tune::Cave); // while in a level: its loop
audio.on_screen(game.screen());
audio.on_mood(mood.mood(), hurry); // the music follows the play
let beat = audio.beat(dt);         // and the picture the music
for event in game.drain_events() {
    audio.on_event(&event);
}
```

Nothing here blocks or allocates per sample; `on_screen` and `on_event`
return at once.

## The cues

Measured at revision `4dbf15a` with
`sonomorph-render --measure` (render length, sample peak and RMS of the
untrimmed render) and from `OUT_DIR` (the embedded length after build.rs's
trim). Peaks are below full scale in every cue; the mixer's gains and
`MixerConfig::master` (1.5, into `tanh`) set the balance between them.

| Cue | Score | What it is for | Embedded | Rendered | Peak | RMS |
|---|---|---|---|---|---|---|
| `Title` | `audio/music/title.abc` | Main menu loop: F major, 120 BPM, 16 bars, A/B with a C7 turnaround | 32.000 s (loop) | 32.000 s | -5.65 dBFS | -18.5 dBFS |
| `Level` | `audio/music/level.abc` | Gameplay loop: G major, 150 BPM, 16 bars, bouncing hook (A), relative-minor climb and D7 turnaround (B) | 25.600 s (loop) | 25.600 s | -3.93 dBFS | -18.1 dBFS |
| `Map` | `audio/music/map.abc` | World map loop: C major, 120 BPM, 16 bars | 32.000 s (loop) | not measured | | |
| `Caverns` | `audio/music/caverns.abc` | World 2 loop: A minor, 100 BPM, 12 bars, sparse and echoing | 28.800 s (loop) | not measured | | |
| `Glacier` | `audio/music/glacier.abc` | World 3 loop: D major, 120 BPM, 16 bars, bells | 32.000 s (loop) | not measured | | |
| `Boss` | `audio/music/boss.abc` | Boss fight loop: E minor, 160 BPM, 16 bars, driving bass | 24.000 s (loop) | not measured | | |
| `LevelClear` | `audio/music/level_clear.abc` | Victory stinger, holds the music | 3.399 s | 3.400 s | -2.27 dBFS | -15.4 dBFS |
| `GameOver` | `audio/music/game_over.abc` | Last life lost: descending stinger, holds the music | 3.831 s | 3.875 s | -4.06 dBFS | -17.3 dBFS |
| `Jump` | `audio/sfx/jump.abc` | Rising blip | 0.107 s | 0.160 s | -4.58 dBFS | -15.7 dBFS |
| `Dash` | `audio/sfx/dash.abc` | Lola's dash: a noise whoosh over a pulse zip (not yet measured; budget 0.25 s in the tests) | n/a | n/a | n/a |
| `Meow` | `audio/sfx/meow.abc` | Lola's cat sets off: a two-part pulse slide (not yet measured; budget 0.35 s in the tests) | n/a | n/a | n/a |
| `Swipe` | `audio/sfx/swipe.abc` | The cat's claws: two noise rips and a pop (not yet measured; budget 0.2 s in the tests) | n/a | n/a | n/a |
| `Land` | `audio/sfx/land.abc` | Soft low thud | 0.059 s | 0.100 s | -3.10 dBFS | -15.5 dBFS |
| `Coin` | `audio/sfx/coin.abc` | Bright two-note chime, D6 up a major sixth to B6 | 0.367 s | 0.400 s | -3.19 dBFS | -14.4 dBFS |
| `Stomp` | `audio/sfx/stomp.abc` | Enemy squashed: squelch, then pop | 0.119 s | 0.160 s | -6.30 dBFS | -13.2 dBFS |
| `Hurt` | `audio/sfx/hurt.abc` | Player damaged: harsh, driven, descending tritone | 0.282 s | 0.320 s | -3.83 dBFS | -10.2 dBFS |
| `Die` | `audio/sfx/die.abc` | Life lost: falling diminished arpeggio onto a drooping low A | 1.185 s | 1.200 s | -2.99 dBFS | -13.4 dBFS |
| `Checkpoint` | `audio/sfx/checkpoint.abc` | Ascending flourish to a ringing A6 | 0.626 s | 0.700 s | -3.55 dBFS | -13.8 dBFS |
| `BossHit` | `audio/sfx/boss_hit.abc` | A boss is stomped; lower, its growl as it wakes | 0.300 s | not measured | | |
| `BossDown` | `audio/sfx/boss_down.abc` | A boss is beaten | 1.200 s | not measured | | |

All material is original, written for this game.

The tests (`src/audio/tests.rs`) hold what matters here: every cue is
non-empty and audible and under full scale; each effect is within its own
length budget and sounds within 5 ms of its start; stingers are 2 to 4 s;
loops have their exact bar-length (so they were not trimmed), outlast
everything else, and wrap without a click.

## Changing a sound

1. Edit the `.abc` file and rebuild. build.rs re-renders whatever changed;
   nothing else is needed. The tests say if the result broke a budget.
2. To hear one score without the game, render it with Sonomorph's own CLI,
   from a checkout of Sonomorph at the pinned revision:

   ```sh
   cargo run --release --features render --bin sonomorph-render -- \
       /abs/path/to/NicoloBros/audio/sfx/coin.abc coin.wav
   cargo run --release --features render --bin sonomorph-render -- \
       --measure /abs/path/to/NicoloBros/audio/music/level.abc
   ```

   (`cargo install --git https://github.com/chussenot/sonomorph --rev 4dbf15ac8567a5c4214f3f1d344312dec1bffff1
   --features render sonomorph-render` installs it.) `--measure` prints the
   length, peak, RMS, `sounding_secs` and, for a loop, `seam_jump`: about 1
   is a seam no worse than the music's own steps.
3. To hear what the game makes of it, record a run: `scripts/trailer.sh
   out.mp4 1200 --autoplay --level 2-1` writes picture and sound, without a
   sound card.
4. To add a sound: put a new score in `audio/sfx/` (or `audio/music/`), add a
   variant to `Cue` with its name, its `include_bytes!` arm and its place in
   `Cue::ALL`, give it a `priority`, and have the director play it.

A loop also says what its voices are, in comments that build.rs reads:

```
% @layer base   bass pad
% @layer groove kick hat
% @layer lead   tune
% @layer spark  arp
% @layer danger dread
% @chords G G C D  Em C Am,D G
```

`@chords` has one chord a bar; `Am,D` splits a bar in two. Either every voice is
in exactly one layer, and one layer is `base`, or there is no `@layer` line and
the loop is all `base`: it plays whole and simply does not react. Anything else
fails the build, and chords that do not fill the loop fail the tests.

What this engine expects of a score, learned writing these:

- `%%hold on` in every score. Without it, a written `E4` strikes four times.
- A non-loop renders exactly as many steps as are written and no more: a
  release or an echo past the last written step is cut off. End every effect
  and stinger with rests long enough for its tail (build.rs trims the silence
  afterwards).
- `%%loop on` for music: the render is two passes, the second kept, so the
  start carries the end's tails. Write whole bars; the turnaround in the last
  bar should lead into the first.
- Accidentals apply to the one note they are written on, not to the rest of
  the bar: write every `^c` again.
- Keep each line of notes well under 1,024 characters (the parser reads a
  line at a time into a 1 KB buffer); two bars a line is plenty.
- `L:1/16` with `Q:1/4=<bpm>`: a step is a sixteenth. Effects use fast
  tempos (600 to 750 BPM) for 20 to 25 ms steps.

## Sonomorph limitations encountered

Measured or read in the source at revision `4dbf15a`; none was worked around
by replacing Sonomorph.

1. **`wave=sine` renders a square wave, silently.** `docs/chip8.md` lists
   `sine` among the waveforms and the parser's validation accepts it, but
   `parse_waveform_name` in `engine/chip8/abc.c` has no sine branch and the
   engine's oscillator enum has none: a `wave=sine` score renders
   byte-for-byte the same as `wave=square`, with no warning. The scores here
   use triangle where a soft tone is wanted.
2. **A non-loop's render stops at its last written step.** `docs/chip8.md`
   says a plain score renders "to the end of its last note's release"; in
   practice the render length is the written steps, and a release or a delay
   tail that runs past them is cut, mid-sound. Every effect and stinger here
   ends with rests sized for its tail.
3. **A fresh mixer starts at volume 1 and eases to the first `Volume`.**
   `MixerConfig` has no initial volume, and `Command::Volume` eases
   (exponentially, about a sixth of a second per e-fold) even before anything
   has played. A player who saved a volume of 0, or muted, can hear the first
   fraction of a second of the title music's fade-in: measured on
   `chip8::Mixer`, its loudest 10 ms is about -24 dB under the title music at
   full volume. Mute is
   also not bit-exact silence until the easing has run its course (about
   -50 dB after one second). The tests settle the mixer before measuring
   silence.
4. **Asking for the track already playing restarts it while a held sound
   plays.** `Command::Music(Some(t))` is documented as a no-op when `t` is
   playing, but while a sound that `holds_music` is sounding the mixer fades
   `t` out and restarts it from the top once the held sound ends (checked
   against `chip8::Mixer`: `music_track()` becomes `None`). The director
   never repeats a music request, so the game is not affected; a caller that
   re-sends the current track every frame would be.
5. **No way to stop one effect.** A voice plays to its end; the only cuts are
   `CutHeld` (every sound that holds the music) and `Enable { effects: false }`
   (every effect, at once, without a fade). That is why `Die` holds the music:
   it is the only way to fade it when the game-over stinger follows it.
6. **No clock and no scheduling on the mixer.** It plays what it is told, now;
   a delayed sound or a beat-synchronized change needs the caller's own timing.
   `sonomorph::output::Mix` is what makes that possible: `Band` counts the
   samples in the callback, and hands the mixer each note when it is due.
7. **Device noise on a headless machine.** Opening the device where ALSA
   has no card prints ALSA's own error lines to stderr before Sonomorph's
   `OutputError` comes back; the game then plays silent as designed.
8. **The ABC dialect's edges are only in the source.** One accidental per
   note (not per bar), the 1 KB line buffer, three notes at most in a chord,
   and the instrument merge (a voice keeps its own value only where it differs
   from the defaults) are all in `engine/chip8/abc.c`, not in the docs.
