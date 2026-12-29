use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::ports::RandomPort;
use crate::station::Spacing;
use crate::track::Track;

use super::selection::pick_next;
use super::{Airing, Pool};

#[derive(Debug, Default)]
pub struct Timeline {
    history: Vec<Airing>,
    next: Option<Track>,
}

impl Timeline {
    pub fn resume(mut history: Vec<Airing>) -> Self {
        history.sort_by_key(|airing| airing.starts_at);
        Self {
            history,
            next: None,
        }
    }

    pub fn current(&self) -> Option<&Airing> {
        self.history.last()
    }

    pub fn forget_plan(&mut self) {
        self.next = None;
    }

    pub fn tune_in(
        &mut self,
        now: DateTime<Utc>,
        pool: &Pool,
        spacing: &Spacing,
        random: &dyn RandomPort,
    ) -> Option<Airing> {
        if let Some(current) = self.current().filter(|current| current.covers(now)) {
            return Some(current.clone());
        }

        let track = self.take_next(now, pool, spacing, random)?;
        let already_played = somewhere_inside(&track, random);
        Some(self.air(track, now - already_played))
    }

    pub fn upcoming(
        &mut self,
        pool: &Pool,
        spacing: &Spacing,
        random: &dyn RandomPort,
    ) -> Option<Track> {
        let at = self.current().map_or_else(Utc::now, Airing::ends_at);
        let track = self.take_next(at, pool, spacing, random)?;
        self.next = Some(track.clone());
        Some(track)
    }

    pub fn play(&mut self, track: Track, now: DateTime<Utc>) -> Airing {
        self.next = None;
        self.air(track, now)
    }

    fn take_next(
        &mut self,
        at: DateTime<Utc>,
        pool: &Pool,
        spacing: &Spacing,
        random: &dyn RandomPort,
    ) -> Option<Track> {
        self.next
            .take()
            .filter(|planned| pool.contains(&planned.id))
            .or_else(|| pick_next(pool, spacing, &self.history, at, random).cloned())
    }

    fn air(&mut self, track: Track, starts_at: DateTime<Utc>) -> Airing {
        let airing = Airing { track, starts_at };
        self.history
            .retain(|aired| aired.ends_at() + Spacing::LONGEST > starts_at);
        self.history.push(airing.clone());
        airing
    }
}

fn somewhere_inside(track: &Track, random: &dyn RandomPort) -> Duration {
    let latest_entry = (track.duration.as_secs() * 3 / 4).max(1);
    Duration::from_secs(random.below(latest_entry as usize) as u64)
}
