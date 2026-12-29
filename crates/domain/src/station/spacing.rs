use std::time::Duration;

use crate::errors::DomainError;

const MINUTE: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spacing {
    artist: Duration,
    song: Duration,
}

impl Spacing {
    pub const LONGEST: Duration = Duration::from_secs(7 * 24 * 60 * 60);

    pub fn new(artist: Duration, song: Duration) -> Result<Self, DomainError> {
        if artist > Self::LONGEST || song > Self::LONGEST {
            return Err(DomainError::InvalidInput(
                "a repeat limit can be at most seven days".into(),
            ));
        }
        Ok(Self { artist, song })
    }

    pub fn artist(&self) -> Duration {
        self.artist
    }

    pub fn song(&self) -> Duration {
        self.song
    }
}

impl Default for Spacing {
    fn default() -> Self {
        Self {
            artist: 60 * MINUTE,
            song: 24 * 60 * MINUTE,
        }
    }
}
