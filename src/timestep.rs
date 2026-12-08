pub const DEFAULT_STEP_TIME: f64 = 1. / 60.;
const DEFAULT_MAX_STEPS_PER_FRAME: u32 = 5;

/// Turns variable frame times into a number of fixed simulation steps.
pub struct FixedTimestep {
    step_time: f64,
    max_steps_per_frame: u32,
    lag: f64,
}

impl FixedTimestep {
    pub fn new(step_time: f64, max_steps_per_frame: u32) -> Self {
        FixedTimestep {
            step_time,
            max_steps_per_frame,
            lag: 0.0,
        }
    }

    /// Adds frame time, returns steps to run. Drops lag beyond the cap.
    pub fn steps(&mut self, frame_time: f64) -> u32 {
        self.lag += frame_time;
        let due = (self.lag / self.step_time) as u32;
        if due > self.max_steps_per_frame {
            self.lag = 0.0;
            return self.max_steps_per_frame;
        }
        self.lag -= due as f64 * self.step_time;
        due
    }
}

impl Default for FixedTimestep {
    fn default() -> Self {
        FixedTimestep::new(DEFAULT_STEP_TIME, DEFAULT_MAX_STEPS_PER_FRAME)
    }
}
