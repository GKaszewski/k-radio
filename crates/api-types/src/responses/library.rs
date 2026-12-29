use chrono::{DateTime, Utc};

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LibraryResponse {
    pub address: String,
    pub username: String,
    pub counts_plays: bool,
    pub publishes_stations: bool,
    pub song_count: usize,
    pub refreshed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistResponse {
    pub id: String,
    pub name: String,
}

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RuleOptionsResponse {
    pub artists: Vec<String>,
    pub genres: Vec<String>,
    pub playlists: Vec<PlaylistResponse>,
    pub has_charts: bool,
}
