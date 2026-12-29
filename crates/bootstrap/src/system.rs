use chrono::{DateTime, Utc};
use rand::RngExt;

use domain::ports::{ClockPort, RandomPort};

pub struct SystemClock;

impl ClockPort for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

pub struct SystemRandom;

impl RandomPort for SystemRandom {
    fn below(&self, upper: usize) -> usize {
        rand::rng().random_range(0..upper.max(1))
    }
}
