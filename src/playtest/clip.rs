//! A part of a session shown again: the inputs of its frames, in the time they took.

use std::collections::VecDeque;

use super::tape::{Frame, Part};
use crate::game::Game;

/// The longest a frame is shown, in millionths of a second: a computer may have slept.
const LONGEST: u64 = 250_000;

fn micros(frame: &Frame) -> u64 {
    u64::from(frame.micros).min(LONGEST)
}

/// What is left to show of a part.
pub struct Clip {
    frames: VecDeque<Frame>,
    /// Time passed since the last frame was shown, in millionths of a second.
    waited: u64,
}

impl Clip {
    /// The game of `part` as it was at step `tick`, or a few steps before: where a frame
    /// began. From there on, the clip has what was played. A step after the last one is
    /// the last one.
    pub fn cue(part: &Part, tick: u64) -> (Game, Clip) {
        let mut game = part.header.setup.game();
        let mut frames: VecDeque<Frame> = part.frames.iter().cloned().collect();
        let mut window = None;
        while let Some(frame) = frames.front() {
            window = frame.window.or(window);
            if game.ticks() + frame.steps.len() as u64 > tick {
                break;
            }
            if let Some(begin) = frame.begin {
                game.begin(begin);
            }
            for input in &frame.steps {
                game.step(input);
            }
            game.drain_events();
            frames.pop_front();
        }
        let mut waited = 0;
        if let Some(frame) = frames.front_mut() {
            frame.window = window;
            // Between two frames: at the edge of one, the least jitter would show none, then two.
            waited = micros(frame) / 2;
        }
        (game, Clip { frames, waited })
    }

    /// What was played in the next `secs` seconds, as one frame. `None` when it is over.
    pub fn next(&mut self, secs: f32) -> Option<Frame> {
        if self.frames.is_empty() {
            return None;
        }
        self.waited += (secs * 1e6) as u64;
        let mut shown = Frame::default();
        while let Some(frame) = self.frames.front() {
            // A run begins before the steps of its frame, so not in the middle of another.
            let late = micros(frame) > self.waited;
            if late || (frame.begin.is_some() && !shown.steps.is_empty()) {
                break;
            }
            self.waited -= micros(frame);
            let frame = self.frames.pop_front()?;
            shown.begin = shown.begin.or(frame.begin);
            shown.window = frame.window.or(shown.window);
            shown.marks.extend(frame.marks);
            shown.steps.extend(frame.steps);
        }
        Some(shown)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tape::{Header, Window};
    use super::*;
    use crate::game::{Begin, Input, Setup};

    /// Two hundred frames of 20 ms, with two or three steps each.
    fn part() -> (Part, u64) {
        let setup = Setup {
            begin: Begin::Level(0, 0),
            ..Setup::default()
        };
        let mut game = setup.game();
        let right = Input {
            right: true,
            ..Input::default()
        };
        let frames = (0..200).map(|i| Frame {
            micros: 20_000,
            steps: vec![right; 2 + i % 2],
            ..Frame::default()
        });
        let part = Part {
            header: Header {
                commit: String::new(),
                system: String::new(),
                setup,
            },
            frames: frames.collect(),
            hashes: Vec::new(),
            closed: true,
        };
        for input in part.frames.iter().flat_map(|frame| &frame.steps) {
            game.step(input);
        }
        (part, game.state_hash())
    }

    #[test]
    fn from_any_moment_it_is_the_game_that_was_played() {
        let (part, end) = part();
        for tick in [0, 1, 250, 499, 500, 9_999] {
            let (mut game, mut clip) = Clip::cue(&part, tick);
            assert!(game.ticks() <= tick && game.ticks() + 3 > tick.min(500));
            // On a screen of another speed.
            let mut secs = 0.0;
            while let Some(frame) = clip.next(1.0 / 144.0) {
                frame.steps.iter().for_each(|input| game.step(input));
                secs += 1.0 / 144.0;
            }
            assert_eq!(game.state_hash(), end, "from {tick}");
            let played = (500 - tick.min(500)) as f32 / 125.0;
            assert!((secs - played).abs() < 0.05, "{secs} s, not {played}");
        }
    }

    #[test]
    fn it_is_as_smooth_and_as_calm_as_it_was() {
        let (mut part, _) = part();
        for (i, frame) in part.frames.iter_mut().enumerate() {
            frame.micros = if i % 3 == 0 { 17_100 } else { 16_450 };
        }
        // Somebody closed the lid.
        part.frames[150].micros = 3_000_000_000;
        part.frames[50].window = Some(Window {
            width: 1.0,
            height: 1.0,
            volume: 1.0,
            calm: true,
        });
        let (_, mut clip) = Clip::cue(&part, 250);
        let mut shown = Vec::new();
        while let Some(frame) = clip.next(1.0 / 60.0) {
            shown.push(frame);
            assert!(shown.len() < 200);
        }
        assert!(shown[..40].iter().all(|f| (2..=3).contains(&f.steps.len())));
        assert!(shown[0].window.is_some_and(|window| window.calm));
    }

    #[test]
    fn a_run_begins_before_the_steps_of_its_frame() {
        let (mut part, _) = part();
        part.frames[3].begin = Some(Begin::Run(1));
        let (_, mut clip) = Clip::cue(&part, 0);
        let first = clip.next(1.0).unwrap();
        assert_eq!((first.begin, first.steps.len()), (None, 7));
        let second = clip.next(0.0).unwrap();
        assert_eq!(second.begin, Some(Begin::Run(1)));
    }
}
