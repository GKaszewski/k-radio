use std::collections::HashMap;

use chrono::{DateTime, Utc};

use crate::ports::RandomPort;
use crate::station::Spacing;
use crate::track::{SongKey, Track};

use super::{Airing, Pool, RepeatLimits};

pub fn pick_next<'pool>(
    pool: &'pool Pool,
    spacing: &Spacing,
    history: &[Airing],
    at: DateTime<Utc>,
    random: &dyn RandomPort,
) -> Option<&'pool Track> {
    let limits = RepeatLimits::for_pool(spacing, pool);
    let last_heard = LastHeard::from_history(history);
    let candidates: Vec<(&Track, SongKey)> = pool
        .tracks()
        .iter()
        .map(|track| (track, track.song_key()))
        .collect();
    let rested: Vec<&Track> = candidates
        .iter()
        .filter(|(_, key)| last_heard.has_rested(key, &limits, at))
        .map(|(track, _)| *track)
        .collect();

    if rested.is_empty() {
        return longest_unheard(&candidates, &last_heard, history);
    }

    rested.get(random.below(rested.len())).copied()
}

#[derive(Default)]
struct LastHeard {
    songs: HashMap<SongKey, DateTime<Utc>>,
    artists: HashMap<String, DateTime<Utc>>,
}

impl LastHeard {
    fn from_history(history: &[Airing]) -> Self {
        let mut last_heard = Self::default();
        for airing in history {
            let key = airing.track.song_key();
            let ended = airing.ends_at();
            last_heard
                .artists
                .entry(key.artist().to_string())
                .and_modify(|latest| *latest = ended.max(*latest))
                .or_insert(ended);
            last_heard
                .songs
                .entry(key)
                .and_modify(|latest| *latest = ended.max(*latest))
                .or_insert(ended);
        }
        last_heard
    }

    fn has_rested(&self, key: &SongKey, limits: &RepeatLimits, at: DateTime<Utc>) -> bool {
        let rested_since =
            |ended: &DateTime<Utc>, limit| (at - *ended).to_std().unwrap_or_default() >= limit;
        self.songs
            .get(key)
            .is_none_or(|ended| rested_since(ended, limits.song))
            && self
                .artists
                .get(key.artist())
                .is_none_or(|ended| rested_since(ended, limits.artist))
    }
}

fn longest_unheard<'pool>(
    candidates: &[(&'pool Track, SongKey)],
    last_heard: &LastHeard,
    history: &[Airing],
) -> Option<&'pool Track> {
    let previous = history.last().map(|airing| airing.track.song_key());
    let previous_artist = previous.as_ref().map(SongKey::artist);

    candidates
        .iter()
        .min_by_key(|(_, key)| {
            let repeats_the_artist = Some(key.artist()) == previous_artist;
            (repeats_the_artist, last_heard.songs.get(key))
        })
        .map(|(track, _)| *track)
}
