use std::time::Duration;

use serde::{Deserialize, Serialize};

use domain::track::{Gain, Genre, Track, TrackId};

#[derive(Serialize, Deserialize)]
pub struct StoredTrack {
    id: String,
    title: String,
    artist: String,
    credited_artists: Vec<String>,
    album: String,
    year: Option<u16>,
    genres: Vec<String>,
    seconds: u64,
    gain: Option<f64>,
}

impl From<&Track> for StoredTrack {
    fn from(track: &Track) -> Self {
        Self {
            id: track.id.value().to_string(),
            title: track.title.clone(),
            artist: track.artist.clone(),
            credited_artists: track.credited_artists.clone(),
            album: track.album.clone(),
            year: track.year,
            genres: track
                .genres
                .iter()
                .map(|genre| genre.value().to_string())
                .collect(),
            seconds: track.duration.as_secs(),
            gain: track.gain.map(|gain| gain.value()),
        }
    }
}

impl From<StoredTrack> for Track {
    fn from(stored: StoredTrack) -> Self {
        Self {
            id: TrackId::new(stored.id),
            title: stored.title,
            artist: stored.artist,
            credited_artists: stored.credited_artists,
            album: stored.album,
            year: stored.year,
            genres: stored.genres.into_iter().map(Genre::new).collect(),
            duration: Duration::from_secs(stored.seconds),
            gain: stored.gain.map(Gain::new),
        }
    }
}
