use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::requests::RulesBody;

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OnAirResponse {
    pub track_id: String,
    pub title: String,
    pub artist: String,
    pub lead_artist: String,
    pub album: String,
    pub starts_at: DateTime<Utc>,
    pub duration_seconds: u64,
}

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StationResponse {
    pub id: Uuid,
    pub name: String,
    pub colour: String,
    pub rules: RulesBody,
    pub private_url: Option<String>,
    pub share_url: Option<String>,
    pub on_air: Option<OnAirResponse>,
    pub problem: Option<String>,
}

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LinkResponse {
    pub url: String,
}

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StationListResponse {
    pub url: Option<String>,
}

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SampleSongResponse {
    pub title: String,
    pub artist: String,
    pub year: Option<u16>,
}

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PreviewResponse {
    pub song_count: usize,
    pub total_seconds: u64,
    pub samples: Vec<SampleSongResponse>,
    pub artist_rest_minutes: u64,
    pub song_rest_minutes: u64,
    pub limits_are_shortened: bool,
}
