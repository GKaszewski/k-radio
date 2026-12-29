use axum::extract::{Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::IntoResponse;

use api_types::responses::ErrorResponse;
use application::station::ListedStation;
use domain::errors::DomainError;

use crate::errors::ApiError;
use crate::state::AppState;

const EXTENSION: &str = ".m3u";
const M3U: &str = "audio/x-mpegurl; charset=utf-8";

#[utoipa::path(get, path = "/playlist/{file}", tag = "listening",
    operation_id = "openStationList", summary = "An M3U playlist of all your stations",
    description = "The address is the url from /api/v1/station-list. It needs no token.",
    params(("file" = String, Path, description = "The secret of the list and .m3u")),
    responses((status = 200, description = "One entry for each station", content_type = "audio/x-mpegurl", body = String),
        (status = 404, description = "No such list", body = ErrorResponse)))]
pub async fn handle_station_list(
    State(state): State<AppState>,
    Path(file): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let secret = file
        .strip_suffix(EXTENSION)
        .ok_or_else(|| DomainError::NotFound("station list not found".into()))?;
    let stations = state.station_list.open(secret).await?;
    let headers = [(CONTENT_TYPE, M3U), (CACHE_CONTROL, "no-store")];
    Ok((headers, as_m3u(&stations)))
}

fn as_m3u(stations: &[ListedStation]) -> String {
    let entries = stations.iter().map(|listed| {
        let name = listed.station.name.value().replace(char::is_control, " ");
        format!("#EXTINF:-1,{name}\n{}\n", listed.url)
    });
    std::iter::once("#EXTM3U\n".to_string())
        .chain(entries)
        .collect()
}
