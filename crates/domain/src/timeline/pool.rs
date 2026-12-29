use std::collections::{HashMap, HashSet};
use std::time::Duration;

use crate::library::PlaylistId;
use crate::station::{Exclusion, Source, StationRules};
use crate::track::{Track, TrackId};

#[derive(Debug, Default)]
pub struct PoolContext {
    pub playlists: HashMap<PlaylistId, HashSet<TrackId>>,
    pub chart_peaks: HashMap<TrackId, u8>,
}

impl PoolContext {
    fn playlist_holds(&self, playlist: &PlaylistId, track: &Track) -> bool {
        self.playlists
            .get(playlist)
            .is_some_and(|tracks| tracks.contains(&track.id))
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pool(Vec<Track>);

impl Pool {
    pub fn new(tracks: Vec<Track>) -> Self {
        Self(tracks)
    }

    pub fn select(rules: &StationRules, library: &[Track], context: &PoolContext) -> Self {
        Self(
            library
                .iter()
                .filter(|track| matches(rules, track, context))
                .cloned()
                .collect(),
        )
    }

    pub fn tracks(&self) -> &[Track] {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn contains(&self, id: &TrackId) -> bool {
        self.0.iter().any(|track| track.id == *id)
    }

    pub fn total_duration(&self) -> Duration {
        self.0.iter().map(|track| track.duration).sum()
    }

    pub fn artist_count(&self) -> usize {
        self.0
            .iter()
            .map(|track| track.song_key().artist().to_string())
            .collect::<HashSet<_>>()
            .len()
    }
}

fn matches(rules: &StationRules, track: &Track, context: &PoolContext) -> bool {
    !track.duration.is_zero()
        && comes_from_a_source(rules, track, context)
        && rules
            .years
            .is_none_or(|years| track.year.is_some_and(|year| years.contains(year)))
        && (rules.genres.is_empty() || rules.genres.iter().any(|genre| track.has_genre(genre)))
        && rules.chart.is_none_or(|chart| {
            context
                .chart_peaks
                .get(&track.id)
                .is_some_and(|peak| chart.accepts(*peak))
        })
        && !is_excluded(rules, track, context)
}

fn comes_from_a_source(rules: &StationRules, track: &Track, context: &PoolContext) -> bool {
    rules.play_from.is_empty()
        || rules.play_from.iter().any(|source| match source {
            Source::Artist(name) => track.is_by(name),
            Source::Playlist(id) => context.playlist_holds(id, track),
        })
}

fn is_excluded(rules: &StationRules, track: &Track, context: &PoolContext) -> bool {
    rules.never_play.iter().any(|exclusion| match exclusion {
        Exclusion::Genre(genre) => track.has_genre(genre),
        Exclusion::Artist(name) => track.is_by(name),
        Exclusion::Playlist(id) => context.playlist_holds(id, track),
    })
}
