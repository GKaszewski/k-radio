use crate::errors::DomainError;

const MONTHS_IN_A_YEAR: u8 = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChartMonth {
    year: u16,
    month: u8,
}

impl ChartMonth {
    pub fn new(year: u16, month: u8) -> Result<Self, DomainError> {
        if !(1..=MONTHS_IN_A_YEAR).contains(&month) {
            return Err(DomainError::InvalidInput(format!(
                "there is no month number {month}"
            )));
        }
        Ok(Self { year, month })
    }

    pub fn parse(text: &str) -> Result<Self, DomainError> {
        let malformed =
            || DomainError::InvalidInput("a chart month is written like 1998-06".into());
        let (year, month) = text.split_once('-').ok_or_else(malformed)?;
        Self::new(
            year.parse().map_err(|_| malformed())?,
            month.parse().map_err(|_| malformed())?,
        )
    }

    pub fn year(&self) -> u16 {
        self.year
    }

    pub fn month(&self) -> u8 {
        self.month
    }
}

impl std::fmt::Display for ChartMonth {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{:04}-{:02}", self.year, self.month)
    }
}
