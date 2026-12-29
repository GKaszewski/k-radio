use application::station::{Preview, StationDraft};
use domain::station::{StationColour, StationName};
use domain::timeline::Airing;
use domain::track::Track;

use crate::errors::ApiValidationError;
use crate::requests::StationRequest;
use crate::responses::{OnAirResponse, PreviewResponse, SampleSongResponse};

use super::rules::whole_minutes;

impl StationRequest {
    pub fn into_draft(self) -> Result<StationDraft, ApiValidationError> {
        Ok(StationDraft {
            name: StationName::new(self.name)?,
            colour: StationColour::parse(&self.colour)?,
            rules: self.rules.try_into()?,
        })
    }
}

impl From<Airing> for OnAirResponse {
    fn from(airing: Airing) -> Self {
        Self {
            track_id: airing.track.id.value().to_string(),
            lead_artist: airing.track.lead_artist().to_string(),
            title: airing.track.title,
            artist: airing.track.artist,
            album: airing.track.album,
            starts_at: airing.starts_at,
            duration_seconds: airing.track.duration.as_secs(),
        }
    }
}

impl From<&Track> for SampleSongResponse {
    fn from(track: &Track) -> Self {
        Self {
            title: track.title.clone(),
            artist: track.artist.clone(),
            year: track.year,
        }
    }
}

impl PreviewResponse {
    pub fn new(preview: &Preview, limits_are_shortened: bool) -> Self {
        Self {
            song_count: preview.pool.tracks().len(),
            total_seconds: preview.pool.total_duration().as_secs(),
            samples: preview
                .samples
                .iter()
                .map(SampleSongResponse::from)
                .collect(),
            artist_rest_minutes: whole_minutes(preview.limits.artist),
            song_rest_minutes: whole_minutes(preview.limits.song),
            limits_are_shortened,
        }
    }
}
