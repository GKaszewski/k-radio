use crate::errors::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YearRange {
    from: u16,
    to: u16,
}

impl YearRange {
    pub fn new(from: u16, to: u16) -> Result<Self, DomainError> {
        if from > to {
            return Err(DomainError::InvalidInput(
                "the first year must not be after the last one".into(),
            ));
        }
        Ok(Self { from, to })
    }

    pub fn from(&self) -> u16 {
        self.from
    }

    pub fn to(&self) -> u16 {
        self.to
    }

    pub fn contains(&self, year: u16) -> bool {
        (self.from..=self.to).contains(&year)
    }
}
