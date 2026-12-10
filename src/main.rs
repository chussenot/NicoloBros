//! NicoloBros entry point. SKELETON (nb-ajl): the frontend worker (nb-a3s)
//! replaces this with the real loop. It already shows the intended shape: a
//! fixed-timestep accumulator around `Game::step`, events drained once a
//! frame into the audio layer, and drawing that only reads the game.

use macroquad::prelude::*;
use nicolo_bros::audio::{Audio, AudioSettings};
use nicolo_bros::game::{Game, Input, TICK};

mod render;

fn window_conf() -> Conf {
    Conf {
        window_title: "NicoloBros".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();
    let mut audio = Audio::new(AudioSettings::default());
    let mut accumulator = 0.0_f32;
    loop {
        accumulator += get_frame_time().min(0.25);
        let mut input = Input {
            start_pressed: is_key_pressed(KeyCode::Enter),
            ..Input::default()
        };
        while accumulator >= TICK {
            game.step(&input);
            input.start_pressed = false;
            accumulator -= TICK;
        }
        audio.on_screen(game.screen());
        for event in game.drain_events() {
            audio.on_event(&event);
        }
        clear_background(SKYBLUE);
        draw_text(&format!("{:?}", game.screen()), 20.0, 40.0, 32.0, BLACK);
        next_frame().await;
    }
}
