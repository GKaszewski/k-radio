use std::time::Duration;

use chrono::{DateTime, Utc};

const SHORTEST_COUNTED_SONG: Duration = Duration::from_secs(30);
const ALWAYS_ENOUGH: Duration = Duration::from_secs(4 * 60);

#[derive(Debug, Default)]
pub struct HeardMeter {
    devices: usize,
    listening_since: Option<DateTime<Utc>>,
    heard: Duration,
    began_at: Option<DateTime<Utc>>,
    already_counted: bool,
}

impl HeardMeter {
    pub fn device_joined(&mut self, now: DateTime<Utc>) {
        self.devices += 1;
        if self.devices == 1 {
            self.listening_since = Some(now);
            self.began_at.get_or_insert(now);
        }
    }

    pub fn device_left(&mut self, now: DateTime<Utc>) {
        self.devices = self.devices.saturating_sub(1);
        if self.devices == 0 {
            self.heard = self.heard_until(now);
            self.listening_since = None;
        }
    }

    pub fn song_changed(&mut self, now: DateTime<Utc>) {
        let still_listening = (self.devices > 0).then_some(now);
        self.listening_since = still_listening;
        self.began_at = still_listening;
        self.heard = Duration::ZERO;
        self.already_counted = false;
    }

    pub fn take_play(
        &mut self,
        song_duration: Duration,
        now: DateTime<Utc>,
    ) -> Option<DateTime<Utc>> {
        let is_enough = song_duration >= SHORTEST_COUNTED_SONG
            && self.heard_until(now) >= (song_duration / 2).min(ALWAYS_ENOUGH);

        if self.already_counted || !is_enough {
            return None;
        }

        self.already_counted = true;
        self.began_at
    }

    fn heard_until(&self, now: DateTime<Utc>) -> Duration {
        let running = self
            .listening_since
            .and_then(|since| (now - since).to_std().ok())
            .unwrap_or_default();
        self.heard + running
    }
}
