use crate::errors::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkKind {
    Private,
    Share,
}

impl LinkKind {
    pub fn parse(name: &str) -> Result<Self, DomainError> {
        match name {
            "private" => Ok(Self::Private),
            "share" => Ok(Self::Share),
            other => Err(DomainError::InvalidInput(format!(
                "unknown link kind: {other}"
            ))),
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Private => "private",
            Self::Share => "share",
        }
    }
}
