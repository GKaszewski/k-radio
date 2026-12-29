use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use uuid::Uuid;

use api_types::requests::{RulesBody, StationRequest};
use api_types::responses::{
    ErrorResponse, LinkResponse, OnAirResponse, PreviewResponse, StationResponse,
};
use domain::listening::LinkKind;
use domain::station::{Station, StationId, StationRules};
use domain::user::UserId;

use crate::errors::ApiError;
use crate::extractors::{Body, PathId, SessionUser};
use crate::state::AppState;

#[utoipa::path(get, path = "/api/v1/stations",
    operation_id = "listStations", summary = "All stations, with what is on the air", tag = "stations", security(("bearer" = [])),
    responses((status = 200, body = Vec<StationResponse>)))]
pub async fn handle_list(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
) -> Result<Json<Vec<StationResponse>>, ApiError> {
    let mut stations = Vec::new();
    for station in state.stations.owned_by(&user_id).await? {
        stations.push(describe(&state, &user_id, station).await);
    }
    Ok(Json(stations))
}

#[utoipa::path(post, path = "/api/v1/stations",
    operation_id = "createStation", summary = "Create a station", tag = "stations", security(("bearer" = [])),
    request_body = StationRequest,
    responses((status = 201, body = StationResponse),
        (status = 400, description = "No songs match", body = ErrorResponse)))]
pub async fn handle_create(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
    Body(body): Body<StationRequest>,
) -> Result<(StatusCode, Json<StationResponse>), ApiError> {
    let station = state.stations.create(&user_id, body.into_draft()?).await?;
    let response = describe(&state, &user_id, station).await;
    Ok((StatusCode::CREATED, Json(response)))
}

#[utoipa::path(post, path = "/api/v1/stations/preview",
    operation_id = "previewStation", summary = "How much music some rules match", tag = "stations",
    security(("bearer" = [])), request_body = RulesBody,
    responses((status = 200, body = PreviewResponse)))]
pub async fn handle_preview(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
    Body(body): Body<RulesBody>,
) -> Result<Json<PreviewResponse>, ApiError> {
    let rules = StationRules::try_from(body)?;
    let preview = state.stations.preview(&user_id, &rules).await?;
    let limits_are_shortened = preview.limits.are_shorter_than(&rules.spacing);
    Ok(Json(PreviewResponse::new(&preview, limits_are_shortened)))
}

#[utoipa::path(get, path = "/api/v1/stations/{id}",
    operation_id = "getStation", summary = "One station", tag = "stations",
    security(("bearer" = [])), params(("id" = Uuid, Path)),
    responses((status = 200, body = StationResponse),
        (status = 404, description = "No such station", body = ErrorResponse)))]
pub async fn handle_get(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
    PathId(id): PathId<StationId>,
) -> Result<Json<StationResponse>, ApiError> {
    let station = state.stations.find(&user_id, &id).await?;
    Ok(Json(describe(&state, &user_id, station).await))
}

#[utoipa::path(get, path = "/api/v1/stations/{id}/history",
    operation_id = "getStationHistory", summary = "What a station played in the last 8 days", tag = "stations",
    security(("bearer" = [])), params(("id" = Uuid, Path)),
    responses((status = 200, description = "Newest first", body = Vec<OnAirResponse>),
        (status = 404, description = "No such station", body = ErrorResponse)))]
pub async fn handle_history(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
    PathId(id): PathId<StationId>,
) -> Result<Json<Vec<OnAirResponse>>, ApiError> {
    let station = state.stations.find(&user_id, &id).await?;
    let airings = state.broadcaster.recently_aired(&station).await?;
    Ok(Json(airings.into_iter().map(OnAirResponse::from).collect()))
}

#[utoipa::path(put, path = "/api/v1/stations/{id}",
    operation_id = "updateStation", summary = "Change a station", tag = "stations",
    security(("bearer" = [])), params(("id" = Uuid, Path)), request_body = StationRequest,
    responses((status = 200, body = StationResponse),
        (status = 404, description = "No such station", body = ErrorResponse)))]
pub async fn handle_update(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
    PathId(id): PathId<StationId>,
    Body(body): Body<StationRequest>,
) -> Result<Json<StationResponse>, ApiError> {
    let station = state
        .stations
        .update(&user_id, &id, body.into_draft()?)
        .await?;
    Ok(Json(describe(&state, &user_id, station).await))
}

#[utoipa::path(delete, path = "/api/v1/stations/{id}",
    operation_id = "deleteStation", summary = "Delete a station", tag = "stations",
    security(("bearer" = [])), params(("id" = Uuid, Path)),
    responses((status = 204, description = "Deleted"),
        (status = 404, description = "No such station", body = ErrorResponse)))]
pub async fn handle_delete(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
    PathId(id): PathId<StationId>,
) -> Result<StatusCode, ApiError> {
    state.stations.delete(&user_id, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/v1/stations/{id}/links/{kind}",
    operation_id = "replaceStationLink", summary = "Replace a listening link", tag = "stations",
    security(("bearer" = [])),
    params(("id" = Uuid, Path), ("kind" = String, Path, description = "private or share")),
    responses((status = 200, description = "The new link", body = LinkResponse),
        (status = 404, description = "No such station", body = ErrorResponse)))]
pub async fn handle_replace_link(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
    Path((id, kind)): Path<(Uuid, String)>,
) -> Result<Json<LinkResponse>, ApiError> {
    let kind = LinkKind::parse(&kind)?;
    let url = state
        .stations
        .replace_link(&user_id, &StationId::from_uuid(id), kind)
        .await?;
    Ok(Json(LinkResponse { url }))
}

async fn describe(state: &AppState, user_id: &UserId, station: Station) -> StationResponse {
    let (on_air, problem) = match state.broadcaster.on_air(&station).await {
        Ok(on_air) => (on_air.map(OnAirResponse::from), None),
        Err(error) => (None, Some(error.to_string())),
    };
    StationResponse {
        id: station.id.value(),
        private_url: readable_link(state, user_id, &station.id, LinkKind::Private).await,
        share_url: readable_link(state, user_id, &station.id, LinkKind::Share).await,
        name: station.name.value().to_string(),
        colour: station.colour.name().to_string(),
        rules: RulesBody::from(&station.rules),
        on_air,
        problem,
    }
}

async fn readable_link(
    state: &AppState,
    user_id: &UserId,
    id: &StationId,
    kind: LinkKind,
) -> Option<String> {
    match state.stations.link_url(user_id, id, kind).await {
        Ok(url) => Some(url),
        Err(error) => {
            tracing::warn!(station = %id, %error, "a listening link cannot be shown");
            None
        }
    }
}
