use crate::errors::DomainError;

use super::ChartMonth;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChartPeriod {
    from: Option<ChartMonth>,
    to: Option<ChartMonth>,
}

impl ChartPeriod {
    pub fn new(from: Option<ChartMonth>, to: Option<ChartMonth>) -> Result<Self, DomainError> {
        if let (Some(from), Some(to)) = (from, to)
            && from > to
        {
            return Err(DomainError::InvalidInput(
                "the first chart month is after the last one".into(),
            ));
        }
        Ok(Self { from, to })
    }

    pub fn from(&self) -> Option<ChartMonth> {
        self.from
    }

    pub fn to(&self) -> Option<ChartMonth> {
        self.to
    }

    pub fn contains(&self, month: ChartMonth) -> bool {
        self.from.is_none_or(|from| month >= from) && self.to.is_none_or(|to| month <= to)
    }
}
