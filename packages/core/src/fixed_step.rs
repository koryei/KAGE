//! A fixed time-step clock.
//!
//! A game loop wants two different clocks. Physics wants a steady step (say
//! 128 per second), so the same inputs always give the same result. Drawing
//! wants whatever rate the screen runs at, which is never steady. This clock
//! turns the second into the first: you give it how long the last frame took,
//! and it tells you how many fixed steps to run to keep up.

/// How close to a whole step counts as a whole step.
///
/// Dividing two `f32`s that should give exactly 2 can give 1.9999999, and
/// without this slack the clock would fall a step behind forever.
const STEP_TOLERANCE: f32 = 1e-4;

/// An accumulator that turns uneven frame times into whole fixed steps.
#[derive(Debug, Clone, PartialEq)]
pub struct FixedStep {
    step_seconds: f32,
    max_steps_per_frame: u32,
    /// Time taken in but not yet spent on a step, always less than one step.
    accumulator: f32,
}

impl FixedStep {
    /// A clock that runs `step_seconds` per step and never runs more than
    /// `max_steps_per_frame` steps in one frame.
    ///
    /// A step of zero or less would mean an infinite loop, so it is replaced by
    /// the smallest useful positive step instead of panicking.
    pub fn new(step_seconds: f32, max_steps_per_frame: u32) -> FixedStep {
        let step_seconds = if step_seconds.is_finite() && step_seconds > 0.0 {
            step_seconds
        } else {
            f32::EPSILON
        };

        FixedStep {
            step_seconds,
            max_steps_per_frame,
            accumulator: 0.0,
        }
    }

    /// How long one step lasts, in seconds.
    pub fn step_seconds(&self) -> f32 {
        self.step_seconds
    }

    /// The part of a step left over, from 0.0 to 1.0.
    ///
    /// The game is drawn between two steps: `alpha` says how far, so drawing
    /// can blend the last two states and stay smooth at any frame rate.
    pub fn alpha(&self) -> f32 {
        (self.accumulator / self.step_seconds).clamp(0.0, 1.0)
    }

    /// Take in the time `frame_seconds` the last frame took and say how many
    /// whole steps to run now.
    ///
    /// The answer is never more than `max_steps_per_frame`. When the frame took
    /// far too long (a tab in the background, a debugger pause), the time past
    /// the cap is thrown away rather than saved, so the game cannot fall into a
    /// spiral of ever longer catch-up frames.
    pub fn advance(&mut self, frame_seconds: f32) -> u32 {
        // A broken timer or a frame from the future contributes no time.
        if !frame_seconds.is_finite() || frame_seconds <= 0.0 {
            return 0;
        }

        self.accumulator += frame_seconds;

        // A little slack absorbs the rounding error of the division above.
        let wanted = (self.accumulator / self.step_seconds + STEP_TOLERANCE).floor();
        let wanted = wanted.max(0.0) as u32;
        let steps = wanted.min(self.max_steps_per_frame);

        if wanted > steps {
            // Over the cap: drop the rest of this frame's time entirely.
            self.accumulator = 0.0;
        } else {
            self.accumulator -= steps as f32 * self.step_seconds;
            // Rounding can leave a hair below zero; never go backwards.
            self.accumulator = self.accumulator.max(0.0);
        }

        steps
    }
}

#[cfg(test)]
mod tests {
    use super::FixedStep;

    #[test]
    fn a_thirtieth_of_a_second_frame_runs_two_sixtieth_steps() {
        let mut clock = FixedStep::new(1.0 / 60.0, 8);

        assert_eq!(clock.advance(1.0 / 30.0), 2);
        assert_eq!(clock.step_seconds(), 1.0 / 60.0);
    }

    #[test]
    fn tiny_frames_run_nothing_until_they_add_up() {
        let mut clock = FixedStep::new(1.0 / 60.0, 8);

        // One millisecond is far short of a step.
        assert_eq!(clock.advance(0.001), 0);

        // Twenty of them make 20 ms, which is one whole step and a bit over.
        let total: u32 = (0..19).map(|_| clock.advance(0.001)).sum();
        assert_eq!(total, 1);
    }

    #[test]
    fn a_long_frame_is_capped_at_the_maximum() {
        let mut clock = FixedStep::new(1.0 / 60.0, 5);

        // Ten seconds is 600 steps, but the cap is five.
        assert_eq!(clock.advance(10.0), 5);

        // The extra time is discarded, not saved up for the next frame.
        assert_eq!(clock.advance(0.0), 0);
        assert_eq!(clock.advance(1.0 / 60.0), 1);
    }

    #[test]
    fn alpha_stays_between_zero_and_one() {
        let mut clock = FixedStep::new(1.0 / 60.0, 4);

        assert_eq!(clock.alpha(), 0.0);

        let frames = [0.001, 0.004, 0.016, 0.033, 2.0, 0.0, f32::NAN, -1.0, 0.5];
        for frame in frames {
            clock.advance(frame);
            let alpha = clock.alpha();
            assert!(
                (0.0..=1.0).contains(&alpha),
                "alpha {alpha} out of range after a {frame} s frame"
            );
        }
    }

    #[test]
    fn alpha_grows_with_leftover_time() {
        let mut clock = FixedStep::new(1.0, 4);

        assert_eq!(clock.advance(0.25), 0);
        assert_eq!(clock.alpha(), 0.25);

        assert_eq!(clock.advance(0.5), 0);
        assert_eq!(clock.alpha(), 0.75);

        // The next quarter of a second completes the step.
        assert_eq!(clock.advance(0.25), 1);
        assert_eq!(clock.alpha(), 0.0);
    }

    #[test]
    fn a_step_of_zero_does_not_hang_or_divide_by_zero() {
        let mut clock = FixedStep::new(0.0, 4);

        assert!(clock.step_seconds() > 0.0);
        let steps = clock.advance(0.016);
        assert!(steps <= 4);
        assert!(clock.alpha().is_finite());
    }
}
