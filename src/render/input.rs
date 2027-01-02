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
    /// R (draw the zones of chance again).
    pub shake: bool,
    /// T: on the title, the run of the day.
    pub today: bool,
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
    /// G and B: this moment was good, or bad. For a recorded session only.
    pub good: bool,
    pub bad: bool,
    /// `-`.
    pub volume_down: bool,
    /// `=` (the `+` key).
    pub volume_up: bool,
    /// What each player presses if two share the keyboard, keys held included. Read at
    /// every frame: whether it is shared may change between two steps of one.
    pub pads: [Pad; 2],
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
const SHAKE: [KeyCode; 1] = [KeyCode::R];
const RUN: [KeyCode; 3] = [KeyCode::LeftShift, KeyCode::RightShift, KeyCode::X];
const START: [KeyCode; 2] = [KeyCode::Enter, KeyCode::KpEnter];
const PAUSE: [KeyCode; 2] = [KeyCode::Escape, KeyCode::P];
const VOLUME_DOWN: [KeyCode; 2] = [KeyCode::Minus, KeyCode::KpSubtract];
const VOLUME_UP: [KeyCode; 2] = [KeyCode::Equal, KeyCode::KpAdd];

/// The second player's keys: the right half of the keyboard. In the order of a [`Pad`]:
/// left, right, jump, run, dash, cat, slam.
const SECOND: [&[KeyCode]; 7] = [
    &[KeyCode::Left],
    &[KeyCode::Right],
    &[KeyCode::Up],
    &[KeyCode::RightShift],
    &[KeyCode::RightControl, KeyCode::Period],
    &[KeyCode::Slash, KeyCode::Comma],
    &[KeyCode::Down],
];
/// The first player's, in the same order. Those of [`SECOND`] among them are theirs only
/// when they play alone.
const FIRST: [&[KeyCode]; 7] = [&LEFT, &RIGHT, &JUMP, &RUN, &DASH, &FAMILIAR, &DOWN];

/// Reads the keyboard for this frame.
pub fn read_keys() -> (Held, Pressed) {
    read(is_key_down, is_key_pressed)
}

/// Reads a keyboard: `down` says whether a key is down, `hit` whether it went down in
/// this frame.
fn read(down: impl Fn(KeyCode) -> bool, hit: impl Fn(KeyCode) -> bool) -> (Held, Pressed) {
    let any_down = |keys: &[KeyCode]| keys.iter().any(|key| down(*key));
    let any_hit = |keys: &[KeyCode]| keys.iter().any(|key| hit(*key));
    let held = Held {
        left: any_down(&LEFT),
        right: any_down(&RIGHT),
        jump: any_down(&JUMP),
        run: any_down(&RUN),
        up: any_down(&UP),
        down: any_down(&DOWN),
    };
    let own = |keys: &[KeyCode]| -> Vec<KeyCode> {
        let others = |key: &KeyCode| SECOND.iter().any(|keys| keys.contains(key));
        keys.iter().copied().filter(|key| !others(key)).collect()
    };
    let pad = |keys: [Vec<KeyCode>; 7]| {
        let [left, right, jump, run, dash, cat, slam] = keys;
        Pad {
            left: any_down(&left),
            right: any_down(&right),
            jump: any_down(&jump),
            jump_pressed: any_hit(&jump),
            run: any_down(&run),
            dash_pressed: any_hit(&dash),
            familiar_pressed: any_hit(&cat),
            slam_pressed: any_hit(&slam),
        }
    };
    let pressed = Pressed {
        jump: any_hit(&JUMP),
        dash: any_hit(&DASH),
        slam: any_hit(&DOWN),
        switch: any_hit(&SWITCH),
        wait: any_hit(&WAIT),
        familiar: any_hit(&FAMILIAR),
        start: any_hit(&START),
        confirm: any_hit(&CONFIRM),
        leave: hit(KeyCode::Backspace),
        pause: any_hit(&PAUSE),
        escape: hit(KeyCode::Escape),
        mute: hit(KeyCode::M),
        calm: hit(KeyCode::F),
        good: hit(KeyCode::G),
        bad: hit(KeyCode::B),
        volume_down: any_hit(&VOLUME_DOWN),
        volume_up: any_hit(&VOLUME_UP),
        pads: [pad(FIRST.map(own)), pad(SECOND.map(<[KeyCode]>::to_vec))],
        shake: any_hit(&SHAKE),
        today: hit(KeyCode::T),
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
    shake: bool,
    familiar: bool,
    start: bool,
    pause: bool,
    back: bool,
    /// Edges only.
    pads: [Pad; 2],
    /// Enter on the game-over screen means "play again": after the step
    /// that goes back to the map (or the title), press start once more.
    retry: bool,
}

/// The player's controls between frames and steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    held: Held,
    /// Each player's keys of the last frame.
    pads: [Pad; 2],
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
        self.pads = pressed.pads;
        for (waiting, pad) in self.pending.pads.iter_mut().zip(pressed.pads) {
            waiting.jump_pressed |= pad.jump_pressed;
            waiting.dash_pressed |= pad.dash_pressed;
            waiting.slam_pressed |= pad.slam_pressed;
            waiting.familiar_pressed |= pad.familiar_pressed;
        }
        self.pending.jump |= pressed.jump;
        self.pending.dash |= pressed.dash;
        self.pending.slam |= pressed.slam;
        self.pending.switch |= pressed.switch;
        self.pending.wait |= pressed.wait;
        self.pending.shake |= pressed.shake;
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
                // Esc leaves, where Enter would play again.
                self.pending.back |= pressed.pause;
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
            shake_pressed: self.pending.shake,
            slam_pressed: self.pending.slam,
            familiar_pressed: self.pending.familiar,
            up: self.held.up,
            down: self.held.down,
            back_pressed: self.pending.back,
            second: Pad::NONE,
        }
    }

    /// The input for the next step of two players who share the keyboard.
    pub fn input_of_two(&self) -> Input {
        let [first, second] = [0, 1].map(|i| {
            let edges = self.pending.pads[i];
            Pad {
                jump_pressed: edges.jump_pressed,
                dash_pressed: edges.dash_pressed,
                slam_pressed: edges.slam_pressed,
                familiar_pressed: edges.familiar_pressed,
                ..self.pads[i]
            }
        });
        Input {
            start_pressed: self.pending.start,
            pause_pressed: self.pending.pause,
            back_pressed: self.pending.back,
            shake_pressed: self.pending.shake,
            second,
            ..first.into()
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
        assert!(c.input().back_pressed, "a run included");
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
            shake: true,
            ..Pressed::default()
        };
        c.frame(Screen::Playing, Held::default(), pressed);
        c.frame(Screen::Playing, Held::default(), Pressed::default());
        assert!(c.input().switch_pressed && c.input().wait_pressed);
        assert!(c.input().shake_pressed);
        c.stepped(Screen::Playing, Screen::Playing);
        assert!(!c.input().switch_pressed && !c.input().wait_pressed);
        assert!(!c.input().shake_pressed);
    }

    #[test]
    fn each_players_edges_reach_one_step() {
        let mut c = Controls::new();
        let all = Pad {
            left: true,
            jump: true,
            jump_pressed: true,
            dash_pressed: true,
            slam_pressed: true,
            familiar_pressed: true,
            ..Pad::NONE
        };
        for pads in [[all, Pad::NONE], [Pad::NONE, all]] {
            let pressed = Pressed {
                pads,
                ..Pressed::default()
            };
            c.frame(Screen::Playing, Held::default(), pressed);
            // A frame that ran no step loses nothing.
            let held = pads.map(|pad| Pad {
                left: pad.left,
                jump: pad.jump,
                ..Pad::NONE
            });
            let pressed = Pressed {
                pads: held,
                ..Pressed::default()
            };
            c.frame(Screen::Playing, Held::default(), pressed);
            let one = Input {
                second: pads[1],
                ..pads[0].into()
            };
            assert_eq!(c.input_of_two(), one);
            c.stepped(Screen::Playing, Screen::Playing);
            let one = Input {
                second: held[1],
                ..held[0].into()
            };
            assert_eq!(c.input_of_two(), one);
        }
    }

    /// What each player's pad says with only `key` down, and just gone down.
    fn pads(key: KeyCode) -> [Pad; 2] {
        read(|k| k == key, |k| k == key).1.pads
    }

    #[test]
    fn two_players_share_no_key_and_each_can_do_everything() {
        for (keys, player) in [(FIRST, 0), (SECOND, 1)] {
            for (i, keys) in keys.into_iter().enumerate() {
                let does = |pad: Pad| {
                    [
                        pad.left,
                        pad.right,
                        pad.jump && pad.jump_pressed,
                        pad.run,
                        pad.dash_pressed,
                        pad.familiar_pressed,
                        pad.slam_pressed,
                    ]
                };
                let mut only = [false; 7];
                only[i] = true;
                let theirs = |key: &&KeyCode| does(pads(**key)[player]) == only;
                let count = keys.iter().filter(theirs).count();
                assert!(count > 0, "player {player} cannot do {i}");
                if player == 1 {
                    assert_eq!(count, keys.len());
                }
                for key in keys {
                    let [one, two] = pads(*key);
                    let both = one != Pad::NONE && two != Pad::NONE;
                    assert!(!both, "{key:?} is both players'");
                }
            }
        }
        // Nor one of the frontend's own.
        let own: [&[KeyCode]; 4] = [&START, &PAUSE, &VOLUME_DOWN, &VOLUME_UP];
        for key in own.into_iter().flatten() {
            assert_eq!(pads(*key), [Pad::NONE; 2], "{key:?}");
        }
    }

    #[test]
    fn alone_a_player_has_the_whole_keyboard() {
        let both = |key| {
            let (held, pressed) = read(|k| k == key, |k| k == key);
            (held.left, held.run, pressed.jump, pressed.slam)
        };
        assert_eq!(both(KeyCode::Left), (true, false, false, false));
        assert_eq!(both(KeyCode::RightShift), (false, true, false, false));
        assert_eq!(both(KeyCode::Up), (false, false, true, false));
        assert_eq!(both(KeyCode::Down), (false, false, false, true));
    }
}
