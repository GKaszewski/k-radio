#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gain(f64);

impl Gain {
    pub const FALLBACK: Self = Self(-8.0);

    pub fn new(decibels: f64) -> Self {
        Self(decibels)
    }

    pub fn value(&self) -> f64 {
        self.0
    }
}
