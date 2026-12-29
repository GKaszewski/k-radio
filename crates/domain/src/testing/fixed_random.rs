use crate::ports::RandomPort;

pub struct FixedRandom(pub usize);

impl RandomPort for FixedRandom {
    fn below(&self, upper: usize) -> usize {
        self.0 % upper
    }
}
