//! The fixed-timestep accumulator that turns frame time into simulation
//! steps. Pure, so its arithmetic is tested.

/// The longest frame the accumulator accepts, in seconds. A stall (a window
/// drag, a breakpoint) longer than this is cut short, so the game does not
/// try to catch up a whole second of steps at once and fall further behind.
pub const MAX_FRAME_SECS: f32 = 0.25;

/// Counts how many fixed steps each frame owes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixedStep {
    step: f32,
    accumulator: f32,
}

impl FixedStep {
    /// Steps of `step` seconds (the simulation's `TICK`).
    pub fn new(step: f32) -> Self {
        Self {
            step: if step.is_finite() && step > 0.0 {
                step
            } else {
                1.0 / 120.0
            },
            accumulator: 0.0,
        }
    }

    /// Adds a frame of `frame_secs` (clamped to `0..=MAX_FRAME_SECS`; NaN
    /// counts as 0) and returns how many steps to run now. The remainder
    /// carries to the next frame.
    pub fn advance(&mut self, frame_secs: f32) -> u32 {
        let dt = if frame_secs.is_finite() {
            frame_secs.clamp(0.0, MAX_FRAME_SECS)
        } else {
            0.0
        };
        self.accumulator += dt;
        // A step's worth "within rounding" counts as a step: 1/60 s must be
        // exactly two 1/120 s steps, every frame, not one now and then.
        let tolerance = self.step * 1e-3;
        let mut steps = 0;
        while self.accumulator + tolerance >= self.step {
            self.accumulator = (self.accumulator - self.step).max(0.0);
            steps += 1;
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f32 = 1.0 / 120.0;

    #[test]
    fn a_sixtieth_runs_two_ticks() {
        let mut clock = FixedStep::new(TICK);
        for _ in 0..600 {
            assert_eq!(clock.advance(1.0 / 60.0), 2, "exactly two, every frame");
        }
    }

    #[test]
    fn short_frames_accumulate_into_a_step() {
        let mut clock = FixedStep::new(TICK);
        assert_eq!(clock.advance(TICK * 0.4), 0);
        assert_eq!(clock.advance(TICK * 0.4), 0);
        assert_eq!(clock.advance(TICK * 0.4), 1);
        assert_eq!(clock.advance(TICK * 0.7), 0, "the remainder carried over");
        assert_eq!(clock.advance(TICK * 0.2), 1);
    }

    #[test]
    fn a_stall_is_clamped() {
        let mut clock = FixedStep::new(TICK);
        let steps = clock.advance(5.0);
        assert_eq!(steps, (MAX_FRAME_SECS / TICK).round() as u32);
    }

    #[test]
    fn nonsense_frame_times_run_nothing() {
        let mut clock = FixedStep::new(TICK);
        assert_eq!(clock.advance(f32::NAN), 0);
        assert_eq!(clock.advance(-1.0), 0);
        assert_eq!(clock.advance(f32::INFINITY), 0);
        assert_eq!(clock.advance(TICK * 0.99), 0, "nothing was banked");
    }

    #[test]
    fn a_bad_step_size_falls_back_to_the_tick() {
        let mut clock = FixedStep::new(0.0);
        assert_eq!(clock.advance(TICK * 1.5), 1);
    }
}
