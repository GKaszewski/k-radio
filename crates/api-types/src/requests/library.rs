#[derive(serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConnectLibraryRequest {
    pub address: String,
    pub username: String,
    pub password: String,
}

#[derive(serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySettingsRequest {
    pub counts_plays: Option<bool>,
    pub publishes_stations: Option<bool>,
}
