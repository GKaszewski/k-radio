use std::time::Duration;

use serde::Deserialize;

use domain::errors::DomainError;
use domain::library::{Playlist, PlaylistId};
use domain::track::{Gain, Genre, Track, TrackId};

const WRONG_LOGIN_CODES: [u32; 2] = [40, 41];

#[derive(Deserialize)]
struct Envelope {
    #[serde(rename = "subsonic-response")]
    response: Payload,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Payload {
    status: String,
    error: Option<ApiFailure>,
    #[serde(default)]
    pub search_result3: SearchResult,
    #[serde(default)]
    pub playlists: PlaylistList,
    #[serde(default)]
    pub playlist: PlaylistContents,
    #[serde(default)]
    pub starred2: StarredSongs,
    pub user: Option<UserDetails>,
    #[serde(default)]
    pub internet_radio_stations: RadioList,
}

#[derive(Deserialize)]
struct ApiFailure {
    #[serde(default)]
    code: u32,
    #[serde(default)]
    message: String,
}

#[derive(Default, Deserialize)]
pub struct SearchResult {
    #[serde(default)]
    pub song: Vec<Song>,
}

#[derive(Default, Deserialize)]
pub struct PlaylistList {
    #[serde(default)]
    pub playlist: Vec<PlaylistDetails>,
}

#[derive(Deserialize)]
pub struct PlaylistDetails {
    id: String,
    name: String,
}

#[derive(Default, Deserialize)]
pub struct PlaylistContents {
    #[serde(default)]
    pub entry: Vec<PlaylistEntry>,
}

#[derive(Deserialize)]
pub struct PlaylistEntry {
    pub id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserDetails {
    #[serde(default)]
    pub admin_role: bool,
}

#[derive(Default, Deserialize)]
pub struct StarredSongs {
    #[serde(default)]
    pub song: Vec<StarredSong>,
}

#[derive(Deserialize)]
pub struct StarredSong {
    pub id: String,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RadioList {
    #[serde(default)]
    pub internet_radio_station: Vec<RadioDetails>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RadioDetails {
    pub id: String,
    pub stream_url: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    id: String,
    title: String,
    #[serde(default)]
    artist: String,
    #[serde(default)]
    artists: Vec<Named>,
    #[serde(default)]
    album: String,
    year: Option<u16>,
    genre: Option<String>,
    #[serde(default)]
    genres: Vec<Named>,
    #[serde(default)]
    duration: u64,
    #[serde(default)]
    replay_gain: ReplayGain,
}

#[derive(Deserialize)]
struct Named {
    name: String,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReplayGain {
    track_gain: Option<f64>,
}

impl From<Song> for Track {
    fn from(song: Song) -> Self {
        let genres = match song.genres.is_empty() {
            true => song.genre.into_iter().collect(),
            false => names(song.genres),
        };

        Self {
            id: TrackId::new(song.id),
            title: song.title,
            artist: song.artist,
            credited_artists: names(song.artists),
            album: song.album,
            year: song.year.filter(|year| *year > 0),
            genres: genres.into_iter().map(Genre::new).collect(),
            duration: Duration::from_secs(song.duration),
            gain: song.replay_gain.track_gain.map(Gain::new),
        }
    }
}

impl From<PlaylistDetails> for Playlist {
    fn from(details: PlaylistDetails) -> Self {
        Self {
            id: PlaylistId::new(details.id),
            name: details.name,
        }
    }
}

pub fn parse(body: &str) -> Result<Payload, DomainError> {
    let envelope: Envelope = serde_json::from_str(body).map_err(|_| {
        DomainError::Unavailable("this address did not answer like a Subsonic server".into())
    })?;
    let payload = envelope.response;

    if payload.status == "ok" {
        return Ok(payload);
    }

    let failure = payload.error.unwrap_or(ApiFailure {
        code: 0,
        message: "no reason given".into(),
    });
    if WRONG_LOGIN_CODES.contains(&failure.code) {
        return Err(DomainError::InvalidInput(
            "the music library refused this username or password".into(),
        ));
    }
    Err(DomainError::Unavailable(format!(
        "the music library refused: {}",
        failure.message
    )))
}

fn names(named: Vec<Named>) -> Vec<String> {
    named.into_iter().map(|one| one.name).collect()
}
