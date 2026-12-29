use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::track::Track;

#[derive(Debug, Clone, PartialEq)]
pub struct Airing {
    pub track: Track,
    pub starts_at: DateTime<Utc>,
}

impl Airing {
    pub fn ends_at(&self) -> DateTime<Utc> {
        self.starts_at + self.track.duration
    }

    pub fn position_at(&self, now: DateTime<Utc>) -> Duration {
        (now - self.starts_at).to_std().unwrap_or_default()
    }

    pub fn covers(&self, now: DateTime<Utc>) -> bool {
        self.starts_at <= now && now < self.ends_at()
    }
}
