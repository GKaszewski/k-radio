use std::time::Duration;

use crate::track::{Track, TrackId};

pub fn track(id: &str, artist: &str, seconds: u64) -> Track {
    Track {
        id: TrackId::new(id),
        title: format!("Song {id}"),
        artist: artist.to_string(),
        credited_artists: vec![artist.to_string()],
        album: "Album".to_string(),
        year: Some(1995),
        genres: Vec::new(),
        duration: Duration::from_secs(seconds),
        gain: None,
    }
}
