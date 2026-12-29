use crate::errors::DomainError;

const LOWEST_POSITION: u8 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChartRule {
    peaked_at_least: u8,
}

impl ChartRule {
    pub fn new(peaked_at_least: u8) -> Result<Self, DomainError> {
        if !(1..=LOWEST_POSITION).contains(&peaked_at_least) {
            return Err(DomainError::InvalidInput(format!(
                "a chart position is between 1 and {LOWEST_POSITION}"
            )));
        }
        Ok(Self { peaked_at_least })
    }

    pub fn peaked_at_least(&self) -> u8 {
        self.peaked_at_least
    }

    pub fn accepts(&self, peak: u8) -> bool {
        peak <= self.peaked_at_least
    }
}
