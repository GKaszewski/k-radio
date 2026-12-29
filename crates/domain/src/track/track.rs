use std::time::Duration;

use super::{Gain, Genre, SongKey, TrackId};

#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub id: TrackId,
    pub title: String,
    pub artist: String,
    pub credited_artists: Vec<String>,
    pub album: String,
    pub year: Option<u16>,
    pub genres: Vec<Genre>,
    pub duration: Duration,
    pub gain: Option<Gain>,
}

impl Track {
    pub fn song_key(&self) -> SongKey {
        SongKey::new(&self.title, self.lead_artist())
    }

    pub fn is_by(&self, artist: &str) -> bool {
        let wanted = artist.trim().to_lowercase();
        self.artist.trim().to_lowercase() == wanted
            || self
                .credited_artists
                .iter()
                .any(|credited| credited.trim().to_lowercase() == wanted)
    }

    pub fn has_genre(&self, genre: &Genre) -> bool {
        self.genres.contains(genre)
    }

    pub fn lead_artist(&self) -> &str {
        self.credited_artists
            .first()
            .map(String::as_str)
            .unwrap_or(&self.artist)
    }
}
