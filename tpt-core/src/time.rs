//! Time management for physics simulation

use serde::{Serialize, Deserialize};

/// Time step configuration for physics simulation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeStep {
    /// Fixed time step in seconds
    pub dt: f64,
    /// Maximum allowed time step to prevent large jumps
    pub max_dt: f64,
    /// Time scale multiplier (1.0 = real time)
    pub time_scale: f64,
}

impl Default for TimeStep {
    fn default() -> Self {
        Self {
            dt: 1.0 / 60.0, // 60 FPS
            max_dt: 1.0 / 30.0, // Minimum 30 FPS
            time_scale: 1.0,
        }
    }
}

impl TimeStep {
    pub fn new(dt: f64) -> Self {
        Self {
            dt,
            max_dt: dt * 2.0,
            time_scale: 1.0,
        }
    }

    /// Get the effective time step considering time scale
    pub fn effective_dt(&self) -> f64 {
        self.dt * self.time_scale
    }

    /// Clamp a delta time to the maximum allowed
    pub fn clamp_dt(&self, dt: f64) -> f64 {
        dt.min(self.max_dt) * self.time_scale
    }
}

/// Accumulator for fixed time step simulation
#[derive(Debug, Clone)]
pub struct TimeAccumulator {
    accumulator: f64,
    time_step: TimeStep,
}

impl TimeAccumulator {
    pub fn new(time_step: TimeStep) -> Self {
        Self {
            accumulator: 0.0,
            time_step,
        }
    }

    /// Add delta time and return number of fixed steps to perform
    pub fn accumulate(&mut self, dt: f64) -> usize {
        self.accumulator += dt;
        let mut steps = 0;
        while self.accumulator >= self.time_step.effective_dt() {
            self.accumulator -= self.time_step.effective_dt();
            steps += 1;
        }
        steps
    }

    /// Get remaining accumulator time
    pub fn remainder(&self) -> f64 {
        self.accumulator
    }

    /// Reset accumulator
    pub fn reset(&mut self) {
        self.accumulator = 0.0;
    }
}

/// High-precision timer for performance measurement
pub struct Timer {
    start: std::time::Instant,
}

impl Timer {
    pub fn new() -> Self {
        Self {
            start: std::time::Instant::now(),
        }
    }

    /// Get elapsed time in seconds
    pub fn elapsed(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }

    /// Reset the timer
    pub fn reset(&mut self) {
        self.start = std::time::Instant::now();
    }
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}
