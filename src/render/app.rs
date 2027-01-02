//! The frontend's frame: keys in, simulation steps, events out to sound and
//! visual feedback, then drawing.
//!
//! [`App::update`] is the logic. It takes the frame's keys and screen size as
//! arguments, so it runs (and is tested) without a window. [`App::draw`]
//! reads the state and paints it; it changes nothing.

use std::path::Path;

use nicolo_bros::audio::{Audio, AudioSettings, Tune};
use nicolo_bros::game::autopilot::Autopilot;
use nicolo_bros::game::party::{TETHER_X, TETHER_Y};
use nicolo_bros::game::Progress;
use nicolo_bros::game::{
    Begin, Campaign, Game, GameEvent, Input, Level, Party, Run, Screen, Setup, Theme, Vec2, World,
    TICK, TILE,
};
use nicolo_bros::mood::{MoodTracker, HURRY_SECS};
use nicolo_bros::playtest::{self, Clip, Header, Mark, Part, Tape, Window};

use super::atmosphere::{self, Atmosphere};
use super::camera::{Camera, CameraConfig, View};
use super::cli::Options;
use super::debris::{self, Debris};
use super::feel::Feel;
use super::hud::{self, SoundStatus};
use super::input::{Controls, Held, Pressed};
use super::lights;
use super::palette;
use super::particles::{self, Feedback};
use super::recorder;
use super::save::{self, Saver};
use super::screens::{self, TitleInfo};
use super::stage::Look;
use super::timestep::FixedStep;
use super::{entities, fate, nemesis, overworld, signs, tiles, Graphics};

/// How much one press of `-` or `=` changes the volume.
pub const VOLUME_STEP: f32 = 0.1;

/// The longest frame the visual effects advance by, in seconds.
const MAX_VISUAL_DT: f32 = 0.1;

/// How long the sign of a mark stays, s.
const NOTE_SECS: f32 = 0.8;
/// Shown from then on.
const NOT_RECORDED: &str = "NOT RECORDED";

/// Everything the frontend keeps between frames.
pub struct App {
    game: Game,
    /// How `game` started.
    setup: Setup,
    /// Where the session is recorded, with `--playtest`.
    tape: Option<Tape>,
    /// With `--clip`, what was played: it takes the place of the keys.
    clip: Option<Clip>,
    /// The clip is over.
    ended: bool,
    /// A few words about the recording, and how long they have been shown.
    note: Option<(&'static str, f32)>,
    audio: Audio,
    controls: Controls,
    /// With `--autoplay`, the bot that moves the hero.
    autopilot: Option<Autopilot>,
    clock: FixedStep,
    camera: Camera,
    aim: Aim,
    feedback: Feedback,
    debris: Debris,
    /// How the moment feels: the music and the picture follow it.
    mood: MoodTracker,
    feel: Feel,
    air: Atmosphere,
    /// Where the music is, in beats.
    beat: f32,
    /// No shaking, flashing or bending of the picture.
    calm: bool,
    /// The world's step count last frame, to notice a fresh run (it drops).
    last_world_tick: Option<u64>,
    last_screen: Screen,
    /// Seconds on the current screen (menus fade and count in).
    screen_secs: f32,
    /// Seconds since the program started.
    secs: f32,
    /// Keeps the progress in a file; `None` when this run must not.
    saver: Option<Saver>,
    /// The save cannot be used, and is left alone.
    unsaved: bool,
    /// The way the hero last walked on the map.
    map_facing_left: bool,
    /// The level, for the title screen's scrolling backdrop.
    title_level: Level,
}

impl App {
    /// A new game on the title screen (or already playing with `--start` or
    /// `--autoplay`). With `--mute` no audio device is ever opened.
    pub fn new(options: &Options) -> Self {
        let audio = if options.record.is_some() {
            Audio::recording(AudioSettings::default(), recorder::RATE)
        } else if options.mute {
            Audio::silent(AudioSettings {
                muted: true,
                ..AudioSettings::default()
            })
        } else {
            Audio::new(AudioSettings::default())
        };
        // A lab is not in the campaign: it reads and writes no save.
        let save = options.save.as_deref().filter(|_| options.lab.is_none());
        let loaded = save.and_then(save::load);
        let saver = save
            .zip(loaded.clone())
            .map(|(path, loaded)| Saver::new(path.to_owned(), loaded));
        let unsaved = save.is_some() && loaded.is_none();
        let progress = match loaded {
            // Past runs are no part of the campaign.
            Some(loaded) if options.new_game => Progress {
                archive: loaded.archive,
                ..Progress::default()
            },
            loaded => loaded.unwrap_or_default(),
        };
        let setup = setup(options, progress);
        let game = setup.game();
        let view_h = super::camera::VIEW_HEIGHT;
        Self {
            last_screen: game.screen(),
            game,
            setup,
            tape: None,
            clip: None,
            ended: false,
            note: None,
            audio,
            controls: Controls::new(),
            autopilot: options.autoplay.then(Autopilot::default),
            clock: FixedStep::new(TICK),
            camera: Camera::new(view_h * 16.0 / 9.0, view_h, CameraConfig::default()),
            aim: Aim::default(),
            feedback: Feedback::new(),
            debris: Debris::new(),
            mood: MoodTracker::default(),
            feel: Feel::new(),
            air: Atmosphere::new(),
            beat: 0.0,
            calm: options.calm,
            last_world_tick: None,
            screen_secs: 0.0,
            secs: 0.0,
            saver,
            unsaved,
            map_facing_left: false,
            title_level: Level::level1(),
        }
    }

    /// Records the session from here on, as another part of the file at `path`. Call it
    /// before the first frame.
    pub fn record_session(&mut self, path: &Path) -> std::io::Result<()> {
        let header = Header {
            commit: playtest::commit(),
            system: playtest::system(),
            setup: self.setup.clone(),
        };
        self.tape = Some(Tape::open(path, &header)?);
        Ok(())
    }

    /// Shows `part` again from step `tick` on, in place of the game there was. Call it
    /// before the first frame.
    pub fn show_clip(&mut self, part: &Part, tick: u64) {
        let (game, clip) = Clip::cue(part, tick);
        self.last_screen = game.screen();
        self.game = game;
        self.clip = Some(clip);
    }

    fn record_frame(&mut self, secs: f32, width: f32, height: f32) {
        let Some(tape) = &mut self.tape else { return };
        let heard = !self.audio.is_muted() && !self.audio.is_silent();
        tape.window(Window {
            width,
            height,
            volume: if heard { self.audio.volume() } else { 0.0 },
            calm: self.calm,
        });
        if let Err(err) = tape.frame(secs, &self.game) {
            eprintln!("nicolo_bros: the session is no longer recorded: {err}");
            self.tape = None;
            // The player looks here, not at the terminal.
            self.note = Some((NOT_RECORDED, 0.0));
        }
    }

    /// The moment was good, or bad: nothing else happens.
    fn mark(&mut self, pressed: Pressed) {
        let Some(tape) = &mut self.tape else { return };
        let keys = [(pressed.good, Mark::Good), (pressed.bad, Mark::Bad)];
        let marks: Vec<Mark> = keys.iter().filter(|(hit, _)| *hit).map(|k| k.1).collect();
        for mark in &marks {
            tape.mark(*mark);
        }
        self.show_marks(&marks);
    }

    fn show_marks(&mut self, marks: &[Mark]) {
        if let Some(mark) = marks.last() {
            let sign = match mark {
                Mark::Good => "GOOD",
                Mark::Bad => "BAD",
            };
            self.note = Some((sign, 0.0));
        }
    }

    /// The window is about to close.
    pub fn close_session(&mut self) {
        if let Some(Err(err)) = self.tape.take().map(|tape| tape.close(&self.game)) {
            eprintln!("nicolo_bros: the end of the session is not recorded: {err}");
        }
    }

    /// The sound of the frame just played, for `--record`.
    pub fn record_sound(&mut self) -> Vec<f32> {
        self.audio.record(recorder::FRAME)
    }

    /// Two players share the keyboard, in a level.
    fn keys_are_split(&self) -> bool {
        let playing = self.game.screen() == Screen::Playing;
        playing && self.game.world().is_some_and(World::has_two_players)
    }

    /// Esc on the title screen, or in a clip; or the clip is over.
    pub fn wants_quit(&self) -> bool {
        self.ended || self.controls.wants_quit()
    }

    /// One frame of `frame_secs` with these keys, on a `screen_w` x
    /// `screen_h` window.
    pub fn update(
        &mut self,
        frame_secs: f32,
        held: Held,
        pressed: Pressed,
        screen_w: f32,
        screen_h: f32,
    ) {
        let visual_dt = if frame_secs.is_finite() {
            frame_secs.clamp(0.0, MAX_VISUAL_DT)
        } else {
            0.0
        };
        self.secs += visual_dt;
        if let Some((_, secs)) = &mut self.note {
            *secs += visual_dt;
        }
        self.note = self
            .note
            .filter(|(note, secs)| *note == NOT_RECORDED || *secs < NOTE_SECS);
        let clip = self.clip.as_mut().map(|clip| clip.next(frame_secs));
        self.ended = pressed.escape && clip.is_some() || clip == Some(None);
        let clip = clip.map(Option::unwrap_or_default);
        match &clip {
            Some(frame) => {
                self.show_marks(&frame.marks);
                self.calm = frame.window.map_or(self.calm, |window| window.calm);
            }
            None => self.mark(pressed),
        }

        // Sound settings are the frontend's own keys: they never reach the
        // simulation.
        if pressed.mute {
            self.audio.toggle_mute();
        }
        if pressed.calm {
            self.calm = !self.calm;
        }
        if pressed.volume_down {
            self.audio.set_volume(self.audio.volume() - VOLUME_STEP);
        }
        if pressed.volume_up {
            self.audio.set_volume(self.audio.volume() + VOLUME_STEP);
        }

        if self.game.screen() == Screen::Title {
            let begin = if let Some(frame) = &clip {
                frame.begin
            } else if pressed.today {
                Some(Begin::Run(seed_of_the_day()))
            } else if pressed.shake {
                Some(Begin::OwnRun(fresh_seed(false)))
            } else {
                None
            };
            if let Some(begin) = begin {
                self.game.begin(begin);
                if let Some(tape) = &mut self.tape {
                    tape.begin(begin);
                }
            }
        }

        // Simulation: a fixed number of steps for the time that passed.
        self.controls.frame(self.game.screen(), held, pressed);
        let score_before = self.game.world().map(|w| w.score());
        // An impact holds the game's time, a great moment stretches it.
        let pace = match self.game.screen() {
            Screen::Playing => self.feel.pace(),
            _ => 1.0,
        };
        let steps = match &clip {
            Some(frame) => frame.steps.len() as u32,
            None => self.clock.advance(frame_secs * pace),
        };
        for i in 0..steps {
            let before = self.game.screen();
            let input = match &clip {
                Some(frame) => frame.steps[i as usize],
                None => self.step_input(),
            };
            self.game.step(&input);
            if let Some(tape) = &mut self.tape {
                tape.step(&input);
            }
            let after = self.game.screen();
            let begins = self.game.world().is_some_and(|world| world.tick() == 0);
            if begins && after == Screen::Playing {
                // Another level: the bot forgets the last one.
                if let Some(bot) = &mut self.autopilot {
                    *bot = Autopilot::default();
                }
            }
            self.controls.stepped(before, after);
        }
        self.record_frame(frame_secs, screen_w, screen_h);

        // Events, once: to the sound, then to the visual feedback.
        let events = self.game.drain_events();
        let screen = self.game.screen();
        if let Some(world) = self.game.world() {
            self.audio.on_tune(tune(world));
        }
        self.audio.on_screen(screen);
        let fresh = self.is_fresh_run();
        self.follow_mood(&events, fresh, visual_dt * pace);
        self.beat = self.audio.beat(visual_dt);
        for event in &events {
            self.audio.on_event(event);
        }

        if let Some(journey) = self.game.journey() {
            if let (_, Some(dx)) = journey.hero() {
                self.map_facing_left = dx < 0.0;
            }
            if let Some(saver) = &mut self.saver {
                match screen {
                    // The campaign is not open, and `--new-game` may still be thought
                    // better of: only past runs are written, the rest of the file stays.
                    _ if self.game.run().is_some() => {
                        saver.keep_archive(&journey.progress().archive)
                    }
                    Screen::Title => saver.keep_archive(&journey.progress().archive),
                    Screen::Playing => {}
                    _ => saver.keep(journey.progress()),
                }
            }
        }

        if screen != self.last_screen {
            self.last_screen = screen;
            self.screen_secs = 0.0;
        } else {
            self.screen_secs += visual_dt;
        }

        let zoom = View::zoom_for(screen_h);
        self.camera.set_view_size(screen_w / zoom, screen_h / zoom);
        self.update_world_visuals(
            &events,
            score_before,
            fresh,
            visual_dt,
            visual_dt * pace,
            (screen_w, screen_h),
        );
        let (center_x, _) = self.camera.center();
        let (view_w, _) = self.camera.view_size();
        self.audio.set_view(center_x, view_w * 0.5);
    }

    /// The next step's input: the keys, or while playing with `--autoplay`
    /// the bot's moves plus the keys' start and pause presses, so the demo
    /// can still be paused and left.
    fn step_input(&mut self) -> Input {
        // Asked at each step: one frame may hold the end of a pause and the play after it.
        let keys = match self.keys_are_split() {
            true => self.controls.input_of_two(),
            false => self.controls.input(),
        };
        let playing = self.game.screen() == Screen::Playing;
        match (&mut self.autopilot, self.game.world()) {
            (Some(bot), Some(world)) if playing => Input {
                start_pressed: keys.start_pressed,
                pause_pressed: keys.pause_pressed,
                ..bot.input(world)
            },
            _ => keys,
        }
    }

    /// Whether the world in play is not the one of the last frame: its step
    /// count dropped, or there was none.
    fn is_fresh_run(&mut self) -> bool {
        let tick = self.game.world().map(|w| w.tick());
        let last = std::mem::replace(&mut self.last_world_tick, tick);
        tick.is_some_and(|tick| last.is_none_or(|last| tick < last))
    }

    /// Reads the moment, and has the music follow it.
    fn follow_mood(&mut self, events: &[GameEvent], fresh: bool, dt: f32) {
        let mut hurry = false;
        match (self.game.screen(), self.game.world(), self.game.journey()) {
            (Screen::Playing, Some(world), _) => {
                if fresh {
                    self.mood.reset();
                }
                self.mood.play(world, events, dt);
                hurry = world.time_left() < HURRY_SECS;
            }
            (Screen::Map, _, Some(journey)) => {
                let walking = journey.hero().1.is_some();
                self.mood.stroll(walking, self.game.character(), dt);
            }
            (Screen::Title, ..) => self.mood.reset(),
            // Paused, won or lost: the moment stays as it was.
            _ => {}
        }
        self.audio.on_mood(self.mood.mood(), hurry);
    }

    /// 1 on the music's beat, falling to almost 0 before the next.
    fn pulse(&self) -> f32 {
        (-4.0 * self.beat.rem_euclid(1.0)).exp()
    }

    /// Camera and feedback for the world in play: `real` seconds passed, `dt`
    /// of them in the game.
    fn update_world_visuals(
        &mut self,
        events: &[GameEvent],
        score_before: Option<u32>,
        fresh: bool,
        real: f32,
        dt: f32,
        (screen_w, screen_h): (f32, f32),
    ) {
        let pulse = self.pulse();
        let Some(world) = self.game.world() else {
            self.feedback.clear();
            self.feel.clear();
            return;
        };
        let level_w = world.level().width_px();
        let level_h = world.level().height_px();
        let feet = self.aim.at(world);

        if fresh {
            self.feedback.clear();
            self.feel.clear();
            self.debris.reset(world.level());
            self.camera.snap_to(feet.x, feet.y, level_w, level_h);
            let view = View::of(&self.camera, screen_w, screen_h, (0.0, 0.0));
            self.air.reset(world, &view);
        }
        let stomp_points = match score_before {
            Some(before) if !fresh => particles::stomp_points(
                world.score().saturating_sub(before),
                events,
                world.time_bonus(),
            ),
            _ => 0,
        };
        self.feedback.on_events(events, Some(world), stomp_points);
        self.debris.on_events(events, world);
        self.feel.on_events(events, world);

        if self.game.screen() == Screen::Paused {
            self.camera.hold(level_w, level_h);
            return;
        }
        self.feedback.ambient(world, dt);
        self.feedback.update(dt);
        if self.game.screen() == Screen::Playing {
            self.debris.stir(world);
            self.feel.trail(world, self.mood.mood(), dt);
        }
        self.feel.update(real, dt);
        self.debris.update(dt);
        if world.player().is_dead() {
            self.camera.hold(level_w, level_h);
        } else {
            // In a fight, a high jump must not push the boss out of view.
            let low = match world.boss().filter(|b| b.is_fighting()) {
                Some(boss) => feet.y.max(boss.feet().y),
                None => feet.y,
            };
            self.camera.follow(feet.x, low, level_w, level_h, real);
        }
        let view = View::of(&self.camera, screen_w, screen_h, (0.0, 0.0));
        self.air.update(world, &view, pulse, dt);
    }

    /// What the picture's last stage should make of the moment.
    fn look(&self, world: &World, view: &View) -> Look {
        let mood = self.mood.mood();
        let pulse = self.pulse();
        // One heart left: the edges redden with the beat. Otherwise danger
        // closes in, dark.
        let red = mood.frail * (0.34 + if self.calm { 0.0 } else { 0.22 * pulse });
        let dark = mood.danger * 0.3;
        let edge = if red > dark {
            [0.6, 0.05, 0.12, red]
        } else {
            [0.05, 0.04, 0.12, dark]
        };
        Look {
            ambient: lights::ambient(world.level().rules().theme, mood),
            lights: lights::gather(world, view, &self.air, mood, pulse),
            rings: if self.calm {
                Vec::new()
            } else {
                self.feel.rings(view)
            },
            edge,
            saturation: if mood.dead {
                0.25
            } else {
                1.0 + 0.2 * mood.flow - 0.35 * mood.stun
            },
            split: if self.calm {
                0.0
            } else {
                view.scale(4.0) * mood.stun * mood.stun
            },
            glow: 0.45 + 0.4 * mood.flow,
            warmth: 0.07 * mood.flow,
        }
    }

    /// Paints the frame on a `screen_w` x `screen_h` window.
    pub fn draw(&self, gfx: &Graphics, screen_w: f32, screen_h: f32) {
        self.draw_game(gfx, screen_w, screen_h);
        if let Some((note, _)) = self.note {
            hud::draw_note(&gfx.font, note, screen_h);
        }
    }

    fn draw_game(&self, gfx: &Graphics, screen_w: f32, screen_h: f32) {
        let Some(world) = self.game.world() else {
            match self.game.journey() {
                Some(journey) if self.game.screen() == Screen::Map => overworld::draw(
                    journey,
                    self.map_facing_left,
                    &gfx.sprites,
                    &gfx.font,
                    self.secs,
                    screen_w,
                    screen_h,
                ),
                _ => self.draw_title(gfx, screen_w, screen_h),
            }
            return;
        };
        let view = View::of(
            &self.camera,
            screen_w,
            screen_h,
            if self.calm {
                (0.0, 0.0)
            } else {
                self.feedback.shake_offset()
            },
        );
        gfx.stage.open(screen_w, screen_h);
        gfx.background.draw(
            &gfx.sprites,
            &view,
            self.secs,
            world.level().height() as f32 * TILE,
            world.level().rules().theme,
            None,
        );
        tiles::draw(world.level(), &view, &gfx.sprites, &tiles::inside(world));
        tiles::draw_moving(world, &view, &gfx.sprites);
        debris::draw(&self.debris, &view, &gfx.sprites);
        entities::draw(
            world,
            &view,
            &gfx.sprites,
            &self.feedback,
            &self.feel,
            &gfx.stage,
            self.pulse(),
        );
        atmosphere::draw(&self.air, &view);
        gfx.stage.show(&self.look(world, &view), screen_w, screen_h);
        fate::draw(world, &view, &gfx.font);
        fate::draw_dice(world, &view, &gfx.sprites, &gfx.font);
        particles::draw(&self.feedback, &view, &gfx.font, !self.calm);

        let sound = SoundStatus {
            muted: self.audio.is_muted(),
            silent: self.audio.is_silent(),
            volume: self.audio.volume(),
        };
        let blink = screens::blink(self.secs, 0.5);
        hud::draw(
            world,
            sound,
            &gfx.sprites,
            &gfx.font,
            (screen_w, screen_h),
            !blink,
            self.feel.bump(),
        );
        hud::draw_flights(self.feel.flights(), &view, &gfx.sprites);

        if let Some(boss) = world.boss() {
            let nemesis = self.game.run().and_then(Run::nemesis);
            hud::draw_boss(boss, nemesis, &gfx.font, screen_w, screen_h);
            if let Some(nemesis) = nemesis {
                nemesis::draw(nemesis, boss, world, &view, &gfx.font);
            }
        }
        if let Some(run) = self.game.run() {
            signs::draw(run, world, &view, &gfx.font);
            let (node, plan) = (run.node(), run.plan());
            screens::draw_banner(
                &gfx.font,
                &format!("ROOM {} OF {}", node.stage + 1, plan.stages()),
                &node.room.name.to_uppercase(),
                world.tick() as f32 * TICK,
                screen_w,
                screen_h,
            );
        } else if let Some(journey) = self.game.journey() {
            let level = journey.level();
            let number = format!(
                "WORLD {}-{}",
                journey.world().1 + 1,
                level.id.to_uppercase()
            );
            screens::draw_banner(
                &gfx.font,
                &number,
                &level.name.to_uppercase(),
                world.tick() as f32 * TICK,
                screen_w,
                screen_h,
            );
        }

        let high = self.game.high_score();
        let to_map = self.game.journey().is_some();
        let over = matches!(self.game.screen(), Screen::LevelComplete | Screen::GameOver);
        if let Some(run) = self.game.run().filter(|_| over) {
            screens::draw_run_over(&gfx.font, run, world, self.screen_secs, screen_w, screen_h);
            return;
        }
        match self.game.screen() {
            Screen::Paused => {
                let leave = match (self.game.run(), to_map) {
                    (Some(_), _) => Some("GIVE UP THE RUN"),
                    (None, true) => Some("MAP"),
                    (None, false) => None,
                };
                screens::draw_pause(&gfx.font, leave, screen_w, screen_h)
            }
            Screen::LevelComplete => screens::draw_victory(
                &gfx.font,
                world,
                self.game.journey().and_then(|j| j.outcome()),
                high,
                self.screen_secs,
                screen_w,
                screen_h,
            ),
            Screen::GameOver => screens::draw_game_over(
                &gfx.font,
                world,
                high,
                self.screen_secs,
                screen_w,
                screen_h,
            ),
            Screen::Title | Screen::Map | Screen::Playing => {}
        }
    }

    /// The title: the level drifting by behind the logo.
    fn draw_title(&self, gfx: &Graphics, screen_w: f32, screen_h: f32) {
        let zoom = View::zoom_for(screen_h);
        let view_w = screen_w / zoom;
        let view_h = screen_h / zoom;
        let level = &self.title_level;
        // Pan across the first part of the level and back, slowly.
        let span = (level.width_px() * 0.5 - view_w).max(1.0);
        let phase = (self.secs * 24.0 / span).rem_euclid(2.0);
        let along = if phase < 1.0 { phase } else { 2.0 - phase };
        let view = View {
            left: (along * span).round(),
            top: level.height_px() - view_h,
            zoom,
            screen_w,
            screen_h,
        };
        gfx.background.draw(
            &gfx.sprites,
            &view,
            self.secs,
            level.height() as f32 * TILE,
            level.rules().theme,
            Some((palette::DUSK_TOP, palette::DUSK_BOTTOM)),
        );
        tiles::draw(level, &view, &gfx.sprites, &[]);
        let info = TitleInfo {
            high_score: self.game.high_score(),
            party: self.game.party(),
            under_way: self.game.journey().is_some_and(|j| !j.progress().is_new()),
            secs: self.secs,
            unsaved: self.unsaved,
            archive: self.game.journey().map(|j| j.progress().archive.clone()),
        };
        screens::draw_title(&gfx.font, &gfx.sprites, &info, screen_w, screen_h);
    }
}

/// How the game that `options` ask for starts, from what the save holds.
fn setup(options: &Options, progress: Progress) -> Setup {
    let mut party = progress.party();
    if let Some(character) = options.character {
        party.lead = character;
    }
    if options.two_players {
        party = Party::two_players(party.lead);
    } else if options.both {
        party = Party::both(party.lead);
    }
    let fresh = || fresh_seed(options.frames.is_some());
    let begin = if options.run || options.daily {
        match options.seed {
            Some(seed) => Begin::Run(seed),
            None if options.daily => Begin::Run(seed_of_the_day()),
            None => Begin::OwnRun(fresh()),
        }
    } else if options.map || options.lab.is_some() {
        Begin::Enter
    } else if options.start || options.autoplay || options.level.is_some() {
        let name = options.level.as_deref().unwrap_or("1-1");
        let (world, level) = Campaign::shipped().find(name).unwrap_or((0, 0));
        Begin::Level(world, level)
    } else {
        Begin::Title
    };
    Setup {
        fate: options.fate,
        lab: options.lab.clone(),
        seed: options.seed.unwrap_or_else(fresh),
        begin,
        party,
        progress,
    }
}

/// The music `world` asks for.
fn tune(world: &World) -> Tune {
    if world.boss().is_some_and(|b| b.is_fighting()) {
        return Tune::Boss;
    }
    match world.level().rules().theme {
        Theme::Meadow => Tune::Meadow,
        Theme::Cave => Tune::Cave,
        Theme::Glacier => Tune::Glacier,
    }
}

/// Another seed every time the program starts, from the clock: the simulation has none.
/// Not with `--frames`, whose runs can be compared.
fn fresh_seed(headless: bool) -> u64 {
    if headless {
        return 0;
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(0, |since| since.as_nanos() as u64)
}

/// The seed of today's run: the number of days since 1970, in universal time.
fn seed_of_the_day() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    day_of(now.map_or(0, |since| since.as_secs()))
}

fn day_of(secs: u64) -> u64 {
    secs / 86_400
}

/// What the camera looks at.
#[derive(Debug, Default)]
struct Aim {
    /// Two players are further apart than the screen is large, one of them holding a
    /// plate: whether it is the second whom the camera went with.
    away: Option<bool>,
}

impl Aim {
    /// The feet of the hero who is played, or the middle between those of two players.
    /// When one holds a gate open far away: those of the other, until they meet again. A
    /// hop on the plate must not turn the picture around.
    fn at(&mut self, world: &World) -> Vec2 {
        let first = world.player();
        let one = first.feet();
        let Some(second) = world.played().nth(1) else {
            return one;
        };
        let two = second.feet();
        let (dx, dy) = (two.x - one.x, two.y - one.y);
        // Well within reach, or pacing at the limit would swing the picture.
        let reach = if self.away.is_some() { 0.75 } else { 1.0 };
        if dx.abs() <= TETHER_X * reach && dy.abs() <= TETHER_Y * reach {
            self.away = None;
        } else if world.plate_under(first).is_some() {
            self.away = Some(true);
        } else if world.plate_under(second).is_some() {
            self.away = Some(false);
        }
        match self.away {
            Some(true) => two,
            Some(false) => one,
            // In the air they may be further apart for a moment: no jump of the picture.
            None => Vec2::new(
                one.x + dx.clamp(-TETHER_X, TETHER_X) * 0.5,
                one.y + dy.clamp(-TETHER_Y, TETHER_Y) * 0.5,
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nicolo_bros::game::journey::Archive;
    use nicolo_bros::game::{Character, Pad};

    const DT: f32 = 1.0 / 60.0;

    fn muted(start: bool) -> App {
        App::new(&Options {
            mute: true,
            start,
            ..Options::default()
        })
    }

    fn idle(app: &mut App, frames: usize) {
        for _ in 0..frames {
            app.update(DT, Held::default(), Pressed::default(), 1280.0, 720.0);
        }
    }

    fn press(app: &mut App, pressed: Pressed) {
        app.update(DT, Held::default(), pressed, 1280.0, 720.0);
    }

    /// Ten seconds of somebody who cannot play: the same keys each time, from the title
    /// screen through a run, with a pause.
    fn fumble(app: &mut App) -> Vec<u64> {
        let run = Pressed {
            shake: true,
            ..Pressed::default()
        };
        app.update(DT, Held::default(), run, 1280.0, 720.0);
        let mut hashes = Vec::new();
        for i in 0..600 {
            let held = Held {
                right: i % 90 < 70,
                left: i % 90 >= 80,
                jump: i % 40 < 15,
                run: i > 200,
                ..Held::default()
            };
            let pressed = Pressed {
                jump: i % 40 == 0,
                dash: i % 130 == 50,
                pause: i == 300 || i == 320,
                ..Pressed::default()
            };
            // Frames of any length, as on a real screen.
            let secs = DT * (1.0 + (i % 7) as f32 * 0.2);
            app.update(secs, held, pressed, 1280.0, 720.0);
            if i % 60 == 0 {
                hashes.push(app.game.state_hash());
            }
        }
        hashes
    }

    #[test]
    fn a_mark_is_kept_where_it_was_made_and_shown_for_a_moment() {
        let path = std::env::temp_dir().join(format!("nicolo-marks-{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let (good, bad) = (
            Pressed {
                good: true,
                ..Pressed::default()
            },
            Pressed {
                bad: true,
                ..Pressed::default()
            },
        );
        // With `--frames` every start has the same seed.
        let start = || {
            App::new(&Options {
                mute: true,
                start: true,
                frames: Some(1),
                ..Options::default()
            })
        };
        let mut app = start();
        press(&mut app, good);
        assert_eq!(app.note, None, "nothing is recorded: the key does nothing");

        app.record_session(&path).unwrap();
        idle(&mut app, 9);
        press(&mut app, good);
        assert_eq!(app.note, Some(("GOOD", 0.0)));
        let mut unmarked = start();
        idle(&mut app, 1);
        idle(&mut unmarked, 12);
        assert_eq!(app.game.state_hash(), unmarked.game.state_hash());
        idle(&mut app, 60);
        assert_eq!(app.note, None);
        press(
            &mut app,
            Pressed {
                pause: true,
                ..Pressed::default()
            },
        );
        press(&mut app, bad);
        assert_eq!(app.game.screen(), Screen::Paused);
        app.close_session();

        let part = playtest::Session::load(&path).unwrap().parts.remove(0);
        std::fs::remove_file(&path).unwrap();
        let marked = part
            .frames
            .iter()
            .enumerate()
            .filter(|(_, f)| !f.marks.is_empty());
        let marks: Vec<_> = marked.map(|(i, f)| (i, f.marks.clone())).collect();
        assert_eq!(marks, [(9, vec![Mark::Good]), (72, vec![Mark::Bad])]);
    }

    #[test]
    fn a_session_replays_and_recording_it_changes_nothing() {
        let path = std::env::temp_dir().join(format!("nicolo-tape-{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        // The seeds of two games started by hand are never the same.
        let level = |app: &mut App| app.game.begin(Begin::Run(5));
        let mut plain = muted(false);
        level(&mut plain);
        plain.game.set_seed(1);
        let unrecorded = fumble(&mut plain);

        let mut app = muted(false);
        app.setup.seed = 1;
        app.setup.begin = Begin::Run(5);
        app.game = app.setup.game();
        app.record_session(&path).unwrap();
        assert_eq!(fumble(&mut app), unrecorded);
        let last = app.game.state_hash();
        app.close_session();

        // A second launch, whose run is begun from the title screen.
        let mut app = muted(false);
        app.record_session(&path).unwrap();
        fumble(&mut app);
        assert!(app.game.run().is_some());
        app.close_session();

        let session = playtest::Session::load(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(session.parts.len(), 2);
        let mut ends = Vec::new();
        for part in &session.parts {
            let mut end = 0;
            assert!(part.closed && part.hashes.len() > 8);
            assert_eq!(part.replay(|_, game, _| end = game.ticks()), None);
            ends.push(end);
        }
        assert_eq!(session.parts[0].hashes.last(), Some(&(ends[0], last)));

        // Shown again from the middle, whatever keys are down, and then it is over.
        for (part, end) in session.parts.iter().zip(ends) {
            let mut app = muted(false);
            app.show_clip(part, end / 2);
            assert!((end / 2 - 6..=end / 2).contains(&app.game.ticks()));
            let held = Held {
                left: true,
                ..Held::default()
            };
            let mut frames = 0;
            while !app.wants_quit() {
                app.update(DT, held, Pressed::default(), 1280.0, 720.0);
                frames += 1;
                assert!(frames < 2000);
            }
            assert_eq!(Some(&(end, app.game.state_hash())), part.hashes.last());
        }
    }

    #[test]
    fn both_heroes_start_and_q_changes_places() {
        let mut app = App::new(&Options {
            mute: true,
            start: true,
            both: true,
            ..Options::default()
        });
        idle(&mut app, 30);
        let heroes = |app: &App| {
            let world = app.game.world().expect("playing");
            let partner = world.partner().expect("both came");
            (world.player().character(), partner.character())
        };
        assert_eq!(heroes(&app), (Character::Nico, Character::Lola));
        press(
            &mut app,
            Pressed {
                switch: true,
                ..Pressed::default()
            },
        );
        assert_eq!(heroes(&app), (Character::Lola, Character::Nico));
    }

    #[test]
    fn two_players_share_the_keyboard_and_the_picture() {
        let mut app = App::new(&Options {
            mute: true,
            start: true,
            two_players: true,
            ..Options::default()
        });
        idle(&mut app, 30);
        assert!(app.keys_are_split());
        let right = Pad {
            right: true,
            ..Pad::NONE
        };
        for _ in 0..60 {
            press(
                &mut app,
                Pressed {
                    pads: [Pad::NONE, right],
                    ..Pressed::default()
                },
            );
        }
        let world = app.game.world().expect("playing");
        let (first, second) = (world.player().feet().x, world.partner().unwrap().feet().x);
        assert!(second > first + 100.0);
        assert_eq!(Aim::default().at(world).x, (first + second) * 0.5);

        press(
            &mut app,
            Pressed {
                pause: true,
                ..Pressed::default()
            },
        );
        assert!(!app.keys_are_split(), "a menu is everybody's");
    }

    #[test]
    fn today_is_the_same_run_until_midnight() {
        assert_eq!(day_of(86_400 * 20_000), day_of(86_400 * 20_001 - 1));
        assert_ne!(day_of(86_400 * 20_000), day_of(86_400 * 20_001));
    }

    #[test]
    fn each_way_to_start_a_run_has_its_seed() {
        let seed = |app: &App| app.game.run().unwrap().plan().seed;
        // A shared seed has no nemesis: it is the same run for everybody.
        let own = |app: &App| app.game.run().unwrap().is_own();
        let asked = Options {
            mute: true,
            run: true,
            seed: Some(1234),
            ..Options::default()
        };
        assert_eq!(seed(&App::new(&asked)), 1234);
        assert!(!own(&App::new(&asked)));
        for daily in [false, true] {
            let app = App::new(&Options {
                seed: None,
                run: !daily,
                daily,
                ..asked.clone()
            });
            assert_eq!(own(&app), !daily);
        }
        let key = |today: bool| {
            let mut app = App::new(&Options {
                seed: None,
                run: false,
                ..asked.clone()
            });
            let before = seed_of_the_day();
            press(
                &mut app,
                Pressed {
                    today,
                    shake: !today,
                    ..Pressed::default()
                },
            );
            assert_eq!(own(&app), !today);
            (before..=seed_of_the_day()).contains(&seed(&app))
        };
        assert!(key(true) && !key(false));
    }

    #[test]
    fn a_run_given_up_is_kept_and_the_campaign_in_the_file_stays() {
        let path = std::env::temp_dir().join(format!("nicolo-run-{}.toml", std::process::id()));
        let old = Progress {
            score: 700,
            lives: 5,
            archive: Archive {
                played: 4,
                ..Archive::default()
            },
            ..Progress::default()
        };
        save::store(&path, &old).unwrap();
        let mut app = App::new(&Options {
            mute: true,
            run: true,
            new_game: true,
            seed: Some(3),
            save: Some(path.clone()),
            ..Options::default()
        });
        idle(&mut app, 30);
        press(
            &mut app,
            Pressed {
                pause: true,
                ..Pressed::default()
            },
        );
        idle(&mut app, 30);
        press(
            &mut app,
            Pressed {
                leave: true,
                ..Pressed::default()
            },
        );
        idle(&mut app, 30);
        assert_eq!(app.game.screen(), Screen::Title);
        let kept = save::load(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(
            kept.archive.played, 5,
            "past runs are no part of the campaign"
        );
        let archive = kept.archive.clone();
        assert_eq!(kept, Progress { archive, ..old });
    }

    #[test]
    fn a_save_from_a_later_game_is_neither_played_nor_written() {
        let path = std::env::temp_dir().join(format!("nicolo-later-{}.toml", std::process::id()));
        let app = |text: &str| {
            std::fs::write(&path, text).unwrap();
            let mut app = App::new(&Options {
                mute: true,
                save: Some(path.clone()),
                ..Options::default()
            });
            idle(&mut app, 30);
            let enter = Pressed {
                start: true,
                ..Pressed::default()
            };
            press(&mut app, enter);
            idle(&mut app, 30);
            assert_eq!(app.game.screen(), Screen::Map);
            (app.unsaved, std::fs::read_to_string(&path).unwrap())
        };
        let later = "version = 2\nlives = 9\n";
        assert_eq!(app(later), (true, later.to_owned()));
        let (unsaved, written) = app("lives = 9\n");
        std::fs::remove_file(&path).unwrap();
        assert!(!unsaved);
        assert!(written.contains("version = 1\n") && written.contains("lives = 9\n"));
    }

    #[test]
    fn enter_goes_from_the_title_to_the_map_to_the_first_level() {
        let mut app = muted(false);
        let enter = Pressed {
            start: true,
            ..Pressed::default()
        };
        idle(&mut app, 30);
        assert_eq!(app.game.screen(), Screen::Title);
        press(&mut app, enter);
        assert_eq!(app.game.screen(), Screen::Map);
        idle(&mut app, 30);
        // Walk right, to the first level.
        let right = Held {
            right: true,
            ..Held::default()
        };
        for _ in 0..5 {
            app.update(DT, right, Pressed::default(), 1280.0, 720.0);
        }
        idle(&mut app, 240);
        press(&mut app, enter);
        assert_eq!(app.game.screen(), Screen::Playing);
    }

    #[test]
    fn a_lab_starts_at_once_and_belongs_to_no_campaign() {
        let mut app = App::new(&Options {
            mute: true,
            lab: Some("momentum".into()),
            ..Options::default()
        });
        assert_eq!(app.game.screen(), Screen::Playing);
        assert!(app.game.journey().is_none(), "nothing to save");
        idle(&mut app, 30);
        assert_eq!(app.game.screen(), Screen::Playing);
    }

    #[test]
    fn a_finished_level_is_saved_and_found_again() {
        let folder = std::env::temp_dir().join(format!("nicolo-app-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let options = |autoplay| Options {
            mute: true,
            autoplay,
            save: Some(folder.join("save.toml")),
            ..Options::default()
        };
        let mut app = App::new(&options(true));
        for _ in 0..6000 {
            idle(&mut app, 1);
            if app.game.screen() == Screen::LevelComplete {
                break;
            }
        }
        assert_eq!(app.game.screen(), Screen::LevelComplete);
        // Not even back on the map: the window could close here.
        drop(app);
        let app = App::new(&options(false));
        let journey = app.game.journey().expect("a campaign");
        assert!(journey.progress().cleared.contains("1-meadow/1"));
        let app = App::new(&Options {
            new_game: true,
            ..options(false)
        });
        assert!(app.game.journey().expect("a campaign").progress().is_new());
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn start_flag_begins_playing_with_the_camera_on_the_hero() {
        let mut app = muted(true);
        assert_eq!(app.game.screen(), Screen::Playing);
        idle(&mut app, 120);
        let world = app.game.world().expect("playing");
        let feet = world.player().feet();
        let (left, top) = app.camera.top_left();
        let (w, h) = app.camera.view_size();
        assert!(
            feet.x >= left && feet.x <= left + w,
            "hero in view horizontally"
        );
        assert!(
            feet.y >= top && feet.y <= top + h,
            "hero in view vertically"
        );
        assert!(left >= 0.0 && top >= 0.0, "inside the level");
        assert!((w - 1280.0 / 1.5).abs() < 0.01 && (h - 480.0).abs() < 0.01);
    }

    #[test]
    fn two_hundred_forty_frames_are_four_seconds_of_play() {
        let mut app = muted(true);
        idle(&mut app, 240);
        let ticks = app.game.world().expect("playing").tick();
        assert_eq!(ticks, 480);
    }

    #[test]
    fn autoplay_finishes_the_level_through_the_frame_loop() {
        let mut app = App::new(&Options {
            mute: true,
            autoplay: true,
            ..Options::default()
        });
        assert_eq!(
            app.game.screen(),
            Screen::Playing,
            "--autoplay implies --start"
        );
        // The bot needs 52.2 s of game time; give it a minute of 1/60 s frames.
        for _ in 0..60 * 60 {
            idle(&mut app, 1);
            if app.game.screen() != Screen::Playing {
                break;
            }
        }
        assert_eq!(app.game.screen(), Screen::LevelComplete);
    }

    #[test]
    fn autoplay_can_still_be_paused() {
        let mut app = App::new(&Options {
            mute: true,
            autoplay: true,
            ..Options::default()
        });
        let x0 = app.game.world().expect("playing").player().aabb().x;
        idle(&mut app, 30);
        let x1 = app.game.world().expect("playing").player().aabb().x;
        assert!(x1 > x0, "the bot walks right on its own: {x0} -> {x1}");
        press(
            &mut app,
            Pressed {
                pause: true,
                ..Pressed::default()
            },
        );
        assert_eq!(app.game.screen(), Screen::Paused);
        let frozen = app.game.world().expect("paused").tick();
        idle(&mut app, 30);
        assert_eq!(app.game.world().expect("paused").tick(), frozen);
    }

    #[test]
    fn debris_flies_in_play_holds_while_paused_then_fades() {
        let mut app = playing(&[
            "..............................",
            "...P.ooo...C........G.........",
            "##############################",
        ]);
        walk_right(&mut app, 30);
        assert!(app.debris.pieces().count() > 0, "a coin's bits");
        let pause = Pressed {
            pause: true,
            ..Pressed::default()
        };
        press(&mut app, pause);
        let held: Vec<_> = app.debris.pieces().collect();
        idle(&mut app, 30);
        assert_eq!(app.debris.pieces().collect::<Vec<_>>(), held);
        press(&mut app, pause);
        idle(&mut app, 200);
        assert_eq!(app.debris.pieces().count(), 0, "faded out");
    }

    #[test]
    fn pause_and_resume_through_the_frame_loop() {
        let mut app = muted(true);
        idle(&mut app, 10);
        let pause = Pressed {
            pause: true,
            ..Pressed::default()
        };
        press(&mut app, pause);
        assert_eq!(app.game.screen(), Screen::Paused);
        let frozen = app.game.world().expect("world").tick();
        idle(&mut app, 30);
        assert_eq!(app.game.world().expect("world").tick(), frozen);
        press(&mut app, pause);
        assert_eq!(app.game.screen(), Screen::Playing);
    }

    #[test]
    fn mute_and_volume_keys_change_the_sound_settings() {
        let mut app = muted(false);
        assert!(app.audio.is_muted(), "--mute shows as muted");
        let before = app.audio.volume();
        press(
            &mut app,
            Pressed {
                volume_down: true,
                ..Pressed::default()
            },
        );
        assert!((app.audio.volume() - (before - VOLUME_STEP)).abs() < 1e-4);
        press(
            &mut app,
            Pressed {
                mute: true,
                ..Pressed::default()
            },
        );
        assert!(!app.audio.is_muted(), "M toggles");
    }

    #[test]
    fn escape_on_the_title_asks_to_quit() {
        let mut app = muted(false);
        press(
            &mut app,
            Pressed {
                escape: true,
                pause: true,
                ..Pressed::default()
            },
        );
        assert!(app.wants_quit());
    }

    /// A run of `level` (map rows), already playing.
    fn playing(level: &[&str]) -> App {
        let mut app = muted(false);
        let level = Level::parse(&level.join("\n")).expect("test level parses");
        app.game = Game::with_level(level);
        press(
            &mut app,
            Pressed {
                start: true,
                ..Pressed::default()
            },
        );
        assert_eq!(app.game.screen(), Screen::Playing);
        app
    }

    fn walk_right(app: &mut App, frames: usize) {
        let right = Held {
            right: true,
            ..Held::default()
        };
        for _ in 0..frames {
            app.update(DT, right, Pressed::default(), 1280.0, 720.0);
        }
    }

    #[test]
    fn game_over_then_enter_plays_a_fresh_run() {
        let mut app = playing(&[
            "..............................",
            "...P...........C.........G....",
            "######..######################",
        ]);
        let mut frames = 0;
        while app.game.screen() != Screen::GameOver && frames < 3000 {
            walk_right(&mut app, 1);
            frames += 1;
        }
        assert_eq!(app.game.screen(), Screen::GameOver, "three pit deaths");
        press(
            &mut app,
            Pressed {
                start: true,
                ..Pressed::default()
            },
        );
        idle(&mut app, 1);
        assert_eq!(app.game.screen(), Screen::Playing, "straight back in");
        let world = app.game.world().expect("a new run");
        assert_eq!(world.lives(), 3);
        let feet = world.player().feet();
        let (left, _) = app.camera.top_left();
        let (view_w, _) = app.camera.view_size();
        assert!(
            feet.x >= left && feet.x <= left + view_w,
            "camera on the new run"
        );
    }

    #[test]
    fn reaching_the_goal_shows_the_victory_screen_and_enter_returns_to_the_title() {
        let mut app = playing(&[
            "..............................",
            "...P..ooo...C........G........",
            "##############################",
        ]);
        let mut frames = 0;
        let mut sparkled = false;
        while app.game.screen() != Screen::LevelComplete && frames < 3000 {
            walk_right(&mut app, 1);
            sparkled |= !app.feedback.particles().is_empty();
            frames += 1;
        }
        assert_eq!(app.game.screen(), Screen::LevelComplete);
        assert!(sparkled, "coins and the checkpoint made particles");
        assert!(app.game.world().expect("frozen world").time_bonus() > 0);
        press(
            &mut app,
            Pressed {
                start: true,
                ..Pressed::default()
            },
        );
        assert_eq!(app.game.screen(), Screen::Title);
        assert!(app.game.high_score() > 0);
    }

    #[test]
    fn a_stalled_frame_does_not_spiral() {
        let mut app = muted(true);
        app.update(10.0, Held::default(), Pressed::default(), 1280.0, 720.0);
        let ticks = app.game.world().expect("playing").tick();
        assert_eq!(ticks, 30, "a 10 s stall runs 0.25 s of steps");
    }

    #[test]
    fn both_players_are_on_the_screen_as_far_apart_as_they_may_stand() {
        let camera = CameraConfig::default();
        let view = super::super::camera::VIEW_HEIGHT;
        // The dead zone at its worst, for whoever stands low.
        let low = TETHER_Y * 0.5 + camera.focus_lift + camera.dead_zone_h * 0.5;
        assert!(low < view * 0.5, "{low}");
        let wide = TETHER_X * 0.5 + camera.dead_zone_w * 0.5 + 32.0;
        assert!(wide < view * 16.0 / 9.0 * 0.5, "{wide}");
    }

    #[test]
    fn a_pause_does_not_mix_the_players_keys() {
        let mut app = App::new(&Options {
            mute: true,
            start: true,
            two_players: true,
            ..Options::default()
        });
        idle(&mut app, 30);
        // The second player holds right and jump, on keys that are the first's alone.
        let held = Held {
            right: true,
            jump: true,
            ..Held::default()
        };
        let pad = Pad {
            right: true,
            jump: true,
            ..Pad::NONE
        };
        let frame = |app: &mut App, jump_pressed: bool, pause: bool, secs: f32| {
            let pressed = Pressed {
                jump: jump_pressed,
                pause,
                pads: [
                    Pad::NONE,
                    Pad {
                        jump_pressed,
                        ..pad
                    },
                ],
                ..Pressed::default()
            };
            app.update(secs, held, pressed, 1280.0, 720.0);
        };
        let first = app.game.world().unwrap().player().feet();
        frame(&mut app, true, false, DT);
        frame(&mut app, false, true, DT);
        assert_eq!(app.game.screen(), Screen::Paused);
        // A slow frame resumes and plays several steps.
        frame(&mut app, false, true, 4.0 * DT);
        let world = app.game.world().unwrap();
        assert_eq!(app.game.screen(), Screen::Playing);
        assert_eq!(world.player().feet(), first, "not their keys");
        let mut top = f32::MAX;
        for _ in 0..40 {
            frame(&mut app, false, false, DT);
            let world = app.game.world().unwrap();
            top = top.min(world.partner().unwrap().feet().y);
        }
        assert!(first.y - top > 115.0, "a whole jump: {}", first.y - top);
    }

    #[test]
    fn far_apart_the_picture_leaves_who_holds_the_plate() {
        let map = format!(
            "{}\n_P{}\n{}",
            ".".repeat(60),
            ".".repeat(58),
            "#".repeat(60)
        );
        let mut game = Game::with_level(Level::parse(&map).unwrap());
        game.set_party(Party::two_players(Character::Nico));
        game.step(&Input {
            start_pressed: true,
            ..Input::default()
        });
        for t in 0..480 {
            game.step(&Input {
                left: t < 30,
                second: Pad {
                    right: true,
                    ..Pad::NONE
                },
                ..Input::default()
            });
        }
        let world = game.world().unwrap();
        let (first, second) = (world.player().feet(), world.partner().unwrap().feet());
        assert!(second.x - first.x > TETHER_X, "he holds the plate");
        let mut aim = Aim::default();
        assert_eq!(aim.at(world), second);

        // A hop on the plate changes nothing.
        game.step(&Input {
            jump: true,
            jump_pressed: true,
            ..Input::default()
        });
        let world = game.world().unwrap();
        assert!(world.plate_under(world.player()).is_none());
        assert_eq!(aim.at(world), world.partner().unwrap().feet());

        // Nor does a step back within the limit: only coming back for good.
        let apart = |game: &Game| {
            let world = game.world().unwrap();
            world.partner().unwrap().feet().x - world.player().feet().x
        };
        for (limit, middle) in [(TETHER_X - 20.0, false), (TETHER_X * 0.7, true)] {
            while apart(&game) > limit {
                game.step(&Input {
                    second: Pad {
                        left: true,
                        ..Pad::NONE
                    },
                    ..Input::default()
                });
            }
            let world = game.world().unwrap();
            let second = world.partner().unwrap().feet();
            assert_eq!(aim.at(world) != second, middle);
        }
    }
}
