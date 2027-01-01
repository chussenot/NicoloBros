//! The frontend's frame: keys in, simulation steps, events out to sound and
//! visual feedback, then drawing.
//!
//! [`App::update`] is the logic. It takes the frame's keys and screen size as
//! arguments, so it runs (and is tested) without a window. [`App::draw`]
//! reads the state and paints it; it changes nothing.

use nicolo_bros::audio::{Audio, AudioSettings};
use nicolo_bros::game::autopilot::Autopilot;
use nicolo_bros::game::{Game, GameEvent, Input, Level, Screen, TICK};

use super::camera::{Camera, CameraConfig, View};
use super::cli::Options;
use super::debris::{self, Debris};
use super::hud::{self, SoundStatus};
use super::input::{Controls, Held, Pressed};
use super::palette;
use super::particles::{self, Feedback};
use super::screens::{self, TitleInfo};
use super::timestep::FixedStep;
use super::{entities, tiles, Graphics};

/// How much one press of `-` or `=` changes the volume.
pub const VOLUME_STEP: f32 = 0.1;

/// The longest frame the visual effects advance by, in seconds.
const MAX_VISUAL_DT: f32 = 0.1;

/// Everything the frontend keeps between frames.
pub struct App {
    game: Game,
    audio: Audio,
    controls: Controls,
    /// With `--autoplay`, the bot that moves the hero.
    autopilot: Option<Autopilot>,
    clock: FixedStep,
    camera: Camera,
    feedback: Feedback,
    debris: Debris,
    /// The world's step count last frame, to notice a fresh run (it drops).
    last_world_tick: Option<u64>,
    last_screen: Screen,
    /// Seconds on the current screen (menus fade and count in).
    screen_secs: f32,
    /// Seconds since the program started.
    secs: f32,
    /// The level, for the title screen's scrolling backdrop.
    title_level: Level,
}

impl App {
    /// A new game on the title screen (or already playing with `--start` or
    /// `--autoplay`). With `--mute` no audio device is ever opened.
    pub fn new(options: &Options) -> Self {
        let audio = if options.mute {
            Audio::silent(AudioSettings {
                muted: true,
                ..AudioSettings::default()
            })
        } else {
            Audio::new(AudioSettings::default())
        };
        let mut game = Game::new();
        if let Some(character) = options.character {
            game.set_character(character);
        }
        if options.start || options.autoplay {
            game.step(&Input {
                start_pressed: true,
                ..Input::default()
            });
            game.drain_events();
        }
        let view_h = super::camera::VIEW_HEIGHT;
        Self {
            last_screen: game.screen(),
            game,
            audio,
            controls: Controls::new(),
            autopilot: options.autoplay.then(Autopilot::default),
            clock: FixedStep::new(TICK),
            camera: Camera::new(view_h * 16.0 / 9.0, view_h, CameraConfig::default()),
            feedback: Feedback::new(),
            debris: Debris::new(),
            last_world_tick: None,
            screen_secs: 0.0,
            secs: 0.0,
            title_level: Level::level1(),
        }
    }

    /// Esc on the title screen.
    pub fn wants_quit(&self) -> bool {
        self.controls.wants_quit()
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

        // Sound settings are the frontend's own keys: they never reach the
        // simulation.
        if pressed.mute {
            self.audio.toggle_mute();
        }
        if pressed.volume_down {
            self.audio.set_volume(self.audio.volume() - VOLUME_STEP);
        }
        if pressed.volume_up {
            self.audio.set_volume(self.audio.volume() + VOLUME_STEP);
        }

        // Simulation: a fixed number of steps for the time that passed.
        self.controls.frame(self.game.screen(), held, pressed);
        let score_before = self.game.world().map(|w| w.score());
        for _ in 0..self.clock.advance(frame_secs) {
            let before = self.game.screen();
            let input = self.step_input();
            self.game.step(&input);
            let after = self.game.screen();
            if before == Screen::Title && after == Screen::Playing {
                // A fresh run: the bot forgets the last one.
                if let Some(bot) = &mut self.autopilot {
                    *bot = Autopilot::default();
                }
            }
            self.controls.stepped(before, after);
        }

        // Events, once: to the sound, then to the visual feedback.
        let events = self.game.drain_events();
        let screen = self.game.screen();
        self.audio.on_screen(screen);
        for event in &events {
            self.audio.on_event(event);
        }

        if screen != self.last_screen {
            self.last_screen = screen;
            self.screen_secs = 0.0;
        } else {
            self.screen_secs += visual_dt;
        }

        let zoom = View::zoom_for(screen_h);
        self.camera.set_view_size(screen_w / zoom, screen_h / zoom);
        self.update_world_visuals(&events, score_before, visual_dt);
        let (center_x, _) = self.camera.center();
        let (view_w, _) = self.camera.view_size();
        self.audio.set_view(center_x, view_w * 0.5);
    }

    /// The next step's input: the keys, or while playing with `--autoplay`
    /// the bot's moves plus the keys' start and pause presses, so the demo
    /// can still be paused and left.
    fn step_input(&mut self) -> Input {
        let keys = self.controls.input();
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

    /// Camera and feedback for the world in play.
    fn update_world_visuals(&mut self, events: &[GameEvent], score_before: Option<u32>, dt: f32) {
        let Some(world) = self.game.world() else {
            self.last_world_tick = None;
            self.feedback.clear();
            return;
        };
        let level_w = world.level().width_px();
        let level_h = world.level().height_px();
        let feet = world.player().feet();
        let fresh = self.last_world_tick.is_none_or(|last| world.tick() < last);
        self.last_world_tick = Some(world.tick());

        if fresh {
            self.feedback.clear();
            self.debris.reset(world.level());
            self.camera.snap_to(feet.x, feet.y, level_w, level_h);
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

        if self.game.screen() == Screen::Paused {
            self.camera.hold(level_w, level_h);
            return;
        }
        self.feedback.ambient(world, dt);
        self.feedback.update(dt);
        if self.game.screen() == Screen::Playing {
            self.debris.stir(world);
        }
        self.debris.update(dt);
        if world.player().is_dead() {
            self.camera.hold(level_w, level_h);
        } else {
            self.camera.follow(feet.x, feet.y, level_w, level_h, dt);
        }
    }

    /// Paints the frame on a `screen_w` x `screen_h` window.
    pub fn draw(&self, gfx: &Graphics, screen_w: f32, screen_h: f32) {
        let Some(world) = self.game.world() else {
            self.draw_title(gfx, screen_w, screen_h);
            return;
        };
        let view = View::of(
            &self.camera,
            screen_w,
            screen_h,
            self.feedback.shake_offset(),
        );
        gfx.background.draw(
            &gfx.sprites,
            &view,
            self.secs,
            (palette::SKY_TOP, palette::SKY_BOTTOM),
        );
        tiles::draw(world.level(), &view, &gfx.sprites);
        debris::draw(&self.debris, &view, &gfx.sprites);
        entities::draw(world, &view, &gfx.sprites, &self.feedback);
        particles::draw(&self.feedback, &view, &gfx.font);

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
            screen_w,
            screen_h,
            !blink,
        );

        let high = self.game.high_score();
        match self.game.screen() {
            Screen::Paused => screens::draw_pause(&gfx.font, screen_w, screen_h),
            Screen::LevelComplete => {
                screens::draw_victory(&gfx.font, world, high, self.screen_secs, screen_w, screen_h)
            }
            Screen::GameOver => screens::draw_game_over(
                &gfx.font,
                world,
                high,
                self.screen_secs,
                screen_w,
                screen_h,
            ),
            Screen::Title | Screen::Playing => {}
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
            (palette::DUSK_TOP, palette::DUSK_BOTTOM),
        );
        tiles::draw(level, &view, &gfx.sprites);
        let info = TitleInfo {
            high_score: self.game.high_score(),
            character: self.game.character(),
            secs: self.secs,
        };
        screens::draw_title(&gfx.font, &gfx.sprites, &info, screen_w, screen_h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn starts_on_the_title_and_enter_starts_a_run() {
        let mut app = muted(false);
        idle(&mut app, 30);
        assert_eq!(app.game.screen(), Screen::Title);
        press(
            &mut app,
            Pressed {
                start: true,
                ..Pressed::default()
            },
        );
        assert_eq!(app.game.screen(), Screen::Playing);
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
}
