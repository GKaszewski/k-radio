use axum::Json;
use axum::extract::State;

use api_types::responses::{LinkResponse, StationListResponse};

use crate::errors::ApiError;
use crate::extractors::SessionUser;
use crate::state::AppState;

#[utoipa::path(get, path = "/api/v1/station-list",
    operation_id = "getStationListLink", summary = "The link to a playlist of all your stations",
    description = "The url is null until you create the link.",
    tag = "stations", security(("bearer" = [])),
    responses((status = 200, body = StationListResponse)))]
pub async fn handle_get(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
) -> Result<Json<StationListResponse>, ApiError> {
    let url = match state.station_list.url(&user_id).await {
        Ok(url) => url,
        Err(error) => {
            tracing::warn!(%error, "the station list link cannot be shown");
            None
        }
    };
    Ok(Json(StationListResponse { url }))
}

#[utoipa::path(post, path = "/api/v1/station-list",
    operation_id = "replaceStationListLink", summary = "Create or replace the playlist link",
    description = "The old link stops working. The links of the stations stay the same.",
    tag = "stations", security(("bearer" = [])),
    responses((status = 200, description = "The new link", body = LinkResponse)))]
pub async fn handle_replace(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
) -> Result<Json<LinkResponse>, ApiError> {
    let url = state.station_list.replace_link(&user_id).await?;
    Ok(Json(LinkResponse { url }))
}
