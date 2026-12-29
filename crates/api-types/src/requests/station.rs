#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum SelectorBody {
    Artist(String),
    Playlist(String),
    Genre(String),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RulesBody {
    #[serde(default)]
    pub play_from: Vec<SelectorBody>,
    pub first_year: Option<u16>,
    pub last_year: Option<u16>,
    #[serde(default)]
    pub genres: Vec<String>,
    #[serde(default)]
    pub never_play: Vec<SelectorBody>,
    pub artist_rest_minutes: u32,
    pub song_rest_minutes: u32,
    pub chart_peak: Option<u8>,
    pub chart_from: Option<String>,
    pub chart_to: Option<String>,
}

#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StationRequest {
    pub name: String,
    pub colour: String,
    pub rules: RulesBody,
}
