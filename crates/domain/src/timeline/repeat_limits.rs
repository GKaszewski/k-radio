use std::time::Duration;

use crate::station::Spacing;

use super::Pool;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RepeatLimits {
    pub artist: Duration,
    pub song: Duration,
}

impl RepeatLimits {
    pub fn for_pool(spacing: &Spacing, pool: &Pool) -> Self {
        Self {
            artist: spacing.artist().min(longest_artist_limit(pool)),
            song: spacing.song().min(pool.total_duration() / 2),
        }
    }

    pub fn are_shorter_than(&self, spacing: &Spacing) -> bool {
        self.artist < spacing.artist() || self.song < spacing.song()
    }
}

fn longest_artist_limit(pool: &Pool) -> Duration {
    let artists = pool.artist_count();
    if artists <= 1 {
        return Duration::ZERO;
    }
    pool.total_duration()
        .mul_f64(artists as f64 / pool.tracks().len() as f64)
        / 2
}
