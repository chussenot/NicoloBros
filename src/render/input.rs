//! Keyboard to [`Input`]: which keys do what, and the one rule that matters
//! most, that every `*_pressed` edge reaches exactly ONE simulation step.
//!
//! A frame can run zero, one or several steps (the loop is a fixed-timestep
//! accumulator). [`Controls`] latches the edges seen in a frame until a step
//! consumes them, so a press is never lost in a frame that runs no step and
//! never seen twice in a frame that runs two (a doubled `pause_pressed` would
//! pause and unpause at once). [`read_keys`] is the only part that talks to
//! macroquad; everything else is pure and tested.

use macroquad::input::{is_key_down, is_key_pressed, KeyCode};
use nicolo_bros::game::{Input, Pad, Screen};

/// Keys held this frame (levels).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub run: bool,
    /// Up and Down walk the map.
    pub up: bool,
    pub down: bool,
}

/// Keys that went down this frame (edges).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pressed {
    pub jump: bool,
    /// C (Lola's dash).
    pub dash: bool,
    /// Down or S (Nico's slam).
    pub slam: bool,
    /// Q or Tab (the other hero's turn).
    pub switch: bool,
    /// E (the other hero waits there, or comes again).
    pub wait: bool,
    /// V (sends Lola's cat).
    pub familiar: bool,
    /// Enter.
    pub start: bool,
    /// Space or Z: enters a level from the map.
    pub confirm: bool,
    /// Backspace: from the pause screen to the map.
    pub leave: bool,
    /// Esc or P.
    pub pause: bool,
    /// Esc alone (quits from the title screen).
    pub escape: bool,
    /// M.
    pub mute: bool,
    /// F: calmer effects, or all of them.
    pub calm: bool,
    /// `-`.
    pub volume_down: bool,
    /// `=` (the `+` key).
    pub volume_up: bool,
}

const LEFT: [KeyCode; 2] = [KeyCode::Left, KeyCode::A];
const RIGHT: [KeyCode; 2] = [KeyCode::Right, KeyCode::D];
const JUMP: [KeyCode; 4] = [KeyCode::Space, KeyCode::Z, KeyCode::W, KeyCode::Up];
const UP: [KeyCode; 2] = [KeyCode::Up, KeyCode::W];
const DOWN: [KeyCode; 2] = [KeyCode::Down, KeyCode::S];
const CONFIRM: [KeyCode; 2] = [KeyCode::Space, KeyCode::Z];
const DASH: [KeyCode; 1] = [KeyCode::C];
const FAMILIAR: [KeyCode; 1] = [KeyCode::V];
const SWITCH: [KeyCode; 2] = [KeyCode::Q, KeyCode::Tab];
const WAIT: [KeyCode; 1] = [KeyCode::E];
const RUN: [KeyCode; 3] = [KeyCode::LeftShift, KeyCode::RightShift, KeyCode::X];
const START: [KeyCode; 2] = [KeyCode::Enter, KeyCode::KpEnter];
const PAUSE: [KeyCode; 2] = [KeyCode::Escape, KeyCode::P];
const VOLUME_DOWN: [KeyCode; 2] = [KeyCode::Minus, KeyCode::KpSubtract];
const VOLUME_UP: [KeyCode; 2] = [KeyCode::Equal, KeyCode::KpAdd];

fn any_down(keys: &[KeyCode]) -> bool {
    keys.iter().any(|key| is_key_down(*key))
}

fn any_pressed(keys: &[KeyCode]) -> bool {
    keys.iter().any(|key| is_key_pressed(*key))
}

/// Reads the keyboard for this frame.
pub fn read_keys() -> (Held, Pressed) {
    let held = Held {
        left: any_down(&LEFT),
        right: any_down(&RIGHT),
        jump: any_down(&JUMP),
        run: any_down(&RUN),
        up: any_down(&UP),
        down: any_down(&DOWN),
    };
    let pressed = Pressed {
        jump: any_pressed(&JUMP),
        dash: any_pressed(&DASH),
        slam: any_pressed(&DOWN),
        switch: any_pressed(&SWITCH),
        wait: any_pressed(&WAIT),
        familiar: any_pressed(&FAMILIAR),
        start: any_pressed(&START),
        confirm: any_pressed(&CONFIRM),
        leave: is_key_pressed(KeyCode::Backspace),
        pause: any_pressed(&PAUSE),
        escape: is_key_pressed(KeyCode::Escape),
        mute: is_key_pressed(KeyCode::M),
        calm: is_key_pressed(KeyCode::F),
        volume_down: any_pressed(&VOLUME_DOWN),
        volume_up: any_pressed(&VOLUME_UP),
    };
    (held, pressed)
}

/// Edges waiting for the next simulation step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Pending {
    jump: bool,
    dash: bool,
    slam: bool,
    switch: bool,
    wait: bool,
    familiar: bool,
    start: bool,
    pause: bool,
    back: bool,
    /// Enter on the game-over screen means "play again": after the step
    /// that goes back to the map (or the title), press start once more.
    retry: bool,
}

/// The player's controls between frames and steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    held: Held,
    pending: Pending,
    quit: bool,
}

impl Controls {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes this frame's keys, while the game shows `screen`. Edges are
    /// added to any still waiting from a frame that ran no step.
    ///
    /// What a key means depends on the screen:
    /// - title: Enter starts, Esc quits;
    /// - map: Enter, Space or Z enters a level, Esc goes back to the title;
    /// - playing / paused: Esc or P pauses and resumes, Enter resumes,
    ///   Backspace on the pause screen leaves the level;
    /// - victory: Enter (or Esc) returns to the map;
    /// - game over: Enter plays again at once, Esc returns to the map.
    pub fn frame(&mut self, screen: Screen, held: Held, pressed: Pressed) {
        self.held = held;
        self.pending.jump |= pressed.jump;
        self.pending.dash |= pressed.dash;
        self.pending.slam |= pressed.slam;
        self.pending.switch |= pressed.switch;
        self.pending.wait |= pressed.wait;
        self.pending.familiar |= pressed.familiar;
        match screen {
            Screen::Title => {
                self.pending.start |= pressed.start;
                self.quit |= pressed.escape;
            }
            Screen::Map => {
                self.pending.start |= pressed.start || pressed.confirm;
                self.pending.back |= pressed.escape;
            }
            Screen::Playing | Screen::Paused => {
                self.pending.start |= pressed.start;
                self.pending.pause |= pressed.pause;
                self.pending.back |= pressed.leave && screen == Screen::Paused;
            }
            Screen::LevelComplete => {
                self.pending.start |= pressed.start || pressed.pause;
            }
            Screen::GameOver => {
                self.pending.start |= pressed.start || pressed.pause;
                self.pending.retry |= pressed.start;
            }
        }
    }

    /// The input for the next step: held keys plus any waiting edges.
    pub fn input(&self) -> Input {
        Input {
            left: self.held.left,
            right: self.held.right,
            jump: self.held.jump,
            jump_pressed: self.pending.jump,
            run: self.held.run,
            start_pressed: self.pending.start,
            pause_pressed: self.pending.pause,
            dash_pressed: self.pending.dash,
            switch_pressed: self.pending.switch,
            wait_pressed: self.pending.wait,
            slam_pressed: self.pending.slam,
            familiar_pressed: self.pending.familiar,
            up: self.held.up,
            down: self.held.down,
            back_pressed: self.pending.back,
            second: Pad::NONE,
        }
    }

    /// A step ran with [`Controls::input`] and took the game from `before`
    /// to `after`. Its edges are spent; a "play again" schedules the second
    /// start press for the next step.
    pub fn stepped(&mut self, before: Screen, after: Screen) {
        let retry = self.pending.retry;
        self.pending = Pending::default();
        if retry && before == Screen::GameOver && matches!(after, Screen::Title | Screen::Map) {
            self.pending.start = true;
        }
    }

    /// Esc was pressed on the title screen.
    pub fn wants_quit(&self) -> bool {
        self.quit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nicolo_bros::game::Game;

    fn jump() -> Pressed {
        Pressed {
            jump: true,
            ..Pressed::default()
        }
    }

    fn start() -> Pressed {
        Pressed {
            start: true,
            ..Pressed::default()
        }
    }

    fn pause() -> Pressed {
        Pressed {
            pause: true,
            ..Pressed::default()
        }
    }

    /// Runs `steps` steps the way the frame loop does.
    fn run(game: &mut Game, controls: &mut Controls, steps: usize) {
        for _ in 0..steps {
            let before = game.screen();
            game.step(&controls.input());
            controls.stepped(before, game.screen());
        }
    }

    #[test]
    fn an_edge_reaches_exactly_one_step() {
        let mut c = Controls::new();
        c.frame(Screen::Playing, Held::default(), jump());
        assert!(c.input().jump_pressed);
        c.stepped(Screen::Playing, Screen::Playing);
        assert!(!c.input().jump_pressed, "cleared after the first step");
    }

    #[test]
    fn calling_the_cat_reaches_exactly_one_step() {
        let mut c = Controls::new();
        let call = Pressed {
            familiar: true,
            ..Pressed::default()
        };
        c.frame(Screen::Playing, Held::default(), call);
        assert!(c.input().familiar_pressed);
        c.stepped(Screen::Playing, Screen::Playing);
        assert!(!c.input().familiar_pressed);
    }

    #[test]
    fn an_edge_waits_through_a_frame_with_no_step() {
        let mut c = Controls::new();
        c.frame(Screen::Playing, Held::default(), jump());
        // No step this frame; next frame the key is no longer "pressed".
        c.frame(Screen::Playing, Held::default(), Pressed::default());
        assert!(c.input().jump_pressed, "still waiting for a step");
    }

    #[test]
    fn held_keys_follow_the_latest_frame() {
        let mut c = Controls::new();
        let held = Held {
            left: true,
            run: true,
            ..Held::default()
        };
        c.frame(Screen::Playing, held, Pressed::default());
        let input = c.input();
        assert!(input.left && input.run && !input.right && !input.jump);
        c.frame(Screen::Playing, Held::default(), Pressed::default());
        assert!(!c.input().left);
    }

    #[test]
    fn pause_in_a_two_step_frame_pauses_once() {
        let mut game = Game::new();
        let mut c = Controls::new();
        c.frame(game.screen(), Held::default(), start());
        run(&mut game, &mut c, 1);
        assert_eq!(game.screen(), Screen::Playing);
        c.frame(game.screen(), Held::default(), pause());
        run(&mut game, &mut c, 2);
        assert_eq!(game.screen(), Screen::Paused, "not paused and unpaused");
        c.frame(game.screen(), Held::default(), pause());
        run(&mut game, &mut c, 3);
        assert_eq!(game.screen(), Screen::Playing);
    }

    #[test]
    fn escape_quits_only_from_the_title() {
        let escape = Pressed {
            escape: true,
            pause: true,
            ..Pressed::default()
        };
        let mut c = Controls::new();
        c.frame(Screen::Playing, Held::default(), escape);
        assert!(!c.wants_quit());
        assert!(c.input().pause_pressed);
        let mut c = Controls::new();
        c.frame(Screen::Title, Held::default(), escape);
        assert!(c.wants_quit());
        assert!(!c.input().pause_pressed);
    }

    #[test]
    fn enter_on_game_over_plays_again_and_escape_goes_to_the_title() {
        let mut c = Controls::new();
        c.frame(Screen::GameOver, Held::default(), start());
        assert!(c.input().start_pressed);
        c.stepped(Screen::GameOver, Screen::Title);
        assert!(c.input().start_pressed, "second press queued");
        c.stepped(Screen::Title, Screen::Playing);
        assert!(!c.input().start_pressed, "and only one");

        let mut c = Controls::new();
        c.frame(Screen::GameOver, Held::default(), pause());
        assert!(c.input().start_pressed, "Esc leaves the game-over screen");
        c.stepped(Screen::GameOver, Screen::Title);
        assert!(!c.input().start_pressed, "but does not start a run");
    }

    #[test]
    fn keys_on_the_map_and_out_of_a_level() {
        let pressed = |pressed: Pressed, screen: Screen| {
            let mut c = Controls::new();
            c.frame(screen, Held::default(), pressed);
            let input = c.input();
            (input.start_pressed, input.back_pressed, c.wants_quit())
        };
        let confirm = Pressed {
            confirm: true,
            jump: true,
            ..Pressed::default()
        };
        assert_eq!(pressed(confirm, Screen::Map), (true, false, false));
        assert_eq!(pressed(confirm, Screen::Paused), (false, false, false));
        // Up jumps in a level; on the map it only walks.
        assert_eq!(pressed(jump(), Screen::Map), (false, false, false));
        let escape = Pressed {
            escape: true,
            pause: true,
            ..Pressed::default()
        };
        assert_eq!(pressed(escape, Screen::Map), (false, true, false));
        let leave = Pressed {
            leave: true,
            ..Pressed::default()
        };
        assert_eq!(pressed(leave, Screen::Paused), (false, true, false));
        assert_eq!(pressed(leave, Screen::Playing), (false, false, false));
    }

    #[test]
    fn victory_screen_returns_to_the_title() {
        let mut c = Controls::new();
        c.frame(Screen::LevelComplete, Held::default(), start());
        assert!(c.input().start_pressed);
        c.stepped(Screen::LevelComplete, Screen::Title);
        assert!(!c.input().start_pressed, "no retry after a victory");
    }

    #[test]
    fn switch_and_wait_reach_one_step_each() {
        let mut c = Controls::new();
        let pressed = Pressed {
            switch: true,
            wait: true,
            ..Pressed::default()
        };
        c.frame(Screen::Playing, Held::default(), pressed);
        c.frame(Screen::Playing, Held::default(), Pressed::default());
        assert!(c.input().switch_pressed && c.input().wait_pressed);
        c.stepped(Screen::Playing, Screen::Playing);
        assert!(!c.input().switch_pressed && !c.input().wait_pressed);
    }
}
