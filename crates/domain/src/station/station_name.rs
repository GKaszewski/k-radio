use crate::errors::DomainError;

const MAX_LENGTH: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StationName(String);

impl StationName {
    pub fn new(name: impl Into<String>) -> Result<Self, DomainError> {
        let name = name.into().trim().to_string();
        let length = name.chars().count();

        if length == 0 || length > MAX_LENGTH || name.chars().any(char::is_control) {
            return Err(DomainError::InvalidInput(format!(
                "a station name must have between 1 and {MAX_LENGTH} characters"
            )));
        }

        Ok(Self(name))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}
