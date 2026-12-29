use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;

use api_types::requests::{ConnectLibraryRequest, LibrarySettingsRequest};
use api_types::responses::{ErrorResponse, LibraryResponse, PlaylistResponse, RuleOptionsResponse};
use application::library::use_cases::{connect, disconnect, options};
use domain::library::LibraryAddress;
use domain::track::TrackId;
use domain::user::UserId;

use crate::errors::ApiError;
use crate::extractors::{Body, SessionUser};
use crate::state::AppState;

#[utoipa::path(get, path = "/api/v1/library",
    operation_id = "getLibrary", summary = "The connected music library", tag = "library", security(("bearer" = [])),
    responses((status = 200, body = LibraryResponse),
        (status = 404, description = "Nothing connected yet", body = ErrorResponse)))]
pub async fn handle_get(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
) -> Result<Json<LibraryResponse>, ApiError> {
    describe(&state, &user_id).await
}

#[utoipa::path(put, path = "/api/v1/library",
    operation_id = "connectLibrary", summary = "Connect a Subsonic library", tag = "library", security(("bearer" = [])),
    request_body = ConnectLibraryRequest,
    responses((status = 200, body = LibraryResponse),
        (status = 400, description = "Wrong address or login", body = ErrorResponse),
        (status = 502, description = "The library did not answer", body = ErrorResponse)))]
pub async fn handle_connect(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
    Body(body): Body<ConnectLibraryRequest>,
) -> Result<Json<LibraryResponse>, ApiError> {
    let command = connect::ConnectCommand {
        user_id: user_id.clone(),
        address: LibraryAddress::new(body.address)?,
        username: body.username,
        password: body.password,
    };
    let deps = connect::Deps {
        connections: state.library.connection_command.clone(),
        known: state.library.connection_query.clone(),
        catalogue: state.library.catalogue.clone(),
        cipher: state.library.cipher.clone(),
        library: state.library.service.clone(),
        directory: state.library.directory.clone(),
    };
    connect::execute(command, &deps).await?;
    describe(&state, &user_id).await
}

#[utoipa::path(delete, path = "/api/v1/library",
    operation_id = "disconnectLibrary", summary = "Disconnect the library, keep the stations", tag = "library", security(("bearer" = [])),
    responses((status = 204, description = "Disconnected")))]
pub async fn handle_disconnect(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
) -> Result<StatusCode, ApiError> {
    let deps = disconnect::Deps {
        connections: state.library.connection_command,
        stations: state.library.directory.stations.clone(),
        directory: state.library.directory,
        broadcaster: state.broadcaster,
    };
    disconnect::execute(&user_id, &deps).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/v1/library/refresh",
    operation_id = "refreshLibrary", summary = "Read the library again", tag = "library",
    security(("bearer" = [])), responses((status = 200, body = LibraryResponse)))]
pub async fn handle_refresh(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
) -> Result<Json<LibraryResponse>, ApiError> {
    state.library.service.refresh(&user_id).await?;
    describe(&state, &user_id).await
}

#[utoipa::path(patch, path = "/api/v1/library/settings",
    operation_id = "changeLibrarySettings", summary = "Change the listening settings", tag = "library",
    security(("bearer" = [])), request_body = LibrarySettingsRequest,
    responses((status = 200, body = LibraryResponse),
        (status = 403, description = "Needs a library admin", body = ErrorResponse)))]
pub async fn handle_settings(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
    Body(body): Body<LibrarySettingsRequest>,
) -> Result<Json<LibraryResponse>, ApiError> {
    if let Some(counts_plays) = body.counts_plays {
        let mut connection = state.library.service.connection(&user_id).await?;
        connection.counts_plays = counts_plays;
        state.library.connection_command.save(&connection).await?;
    }
    if let Some(is_on) = body.publishes_stations {
        state.stations.list_in_directory(&user_id, is_on).await?;
    }
    describe(&state, &user_id).await
}

#[utoipa::path(get, path = "/api/v1/library/options",
    operation_id = "getRuleOptions", summary = "Artists, playlists and genres a station can use", tag = "library",
    security(("bearer" = [])), responses((status = 200, body = RuleOptionsResponse)))]
pub async fn handle_options(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
) -> Result<Json<RuleOptionsResponse>, ApiError> {
    let deps = options::Deps {
        tracks: state.library.tracks,
        catalogue: state.library.catalogue,
        library: state.library.service,
    };
    let options = options::execute(&user_id, &deps).await?;
    Ok(Json(RuleOptionsResponse {
        artists: options.artists,
        genres: options.genres,
        playlists: options
            .playlists
            .into_iter()
            .map(|playlist| PlaylistResponse {
                id: playlist.id.value().to_string(),
                name: playlist.name,
            })
            .collect(),
        has_charts: options.has_charts,
    }))
}

#[utoipa::path(get, path = "/api/v1/library/favourites",
    operation_id = "listFavourites", summary = "Track ids marked as favourite", tag = "library",
    security(("bearer" = [])),
    responses((status = 200, description = "Ids of the favourite songs", body = Vec<String>)))]
pub async fn handle_favourites(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
) -> Result<Json<Vec<String>>, ApiError> {
    let favourites = state.library.favourites.all(&user_id).await?;
    Ok(Json(
        favourites.iter().map(|id| id.value().to_string()).collect(),
    ))
}

#[utoipa::path(put, path = "/api/v1/library/favourites/{id}",
    operation_id = "addFavourite", summary = "Mark a track as favourite", tag = "library",
    security(("bearer" = [])), params(("id" = String, Path)),
    responses((status = 204, description = "Now a favourite in the library")))]
pub async fn handle_add_favourite(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    mark(&state, &user_id, id, true).await
}

#[utoipa::path(delete, path = "/api/v1/library/favourites/{id}",
    operation_id = "removeFavourite", summary = "Unmark a favourite track", tag = "library",
    security(("bearer" = [])), params(("id" = String, Path)),
    responses((status = 204, description = "No longer a favourite")))]
pub async fn handle_remove_favourite(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    mark(&state, &user_id, id, false).await
}

async fn mark(
    state: &AppState,
    user_id: &UserId,
    id: String,
    is_favourite: bool,
) -> Result<StatusCode, ApiError> {
    let id = TrackId::new(id);
    state
        .library
        .favourites
        .mark(user_id, &id, is_favourite)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn describe(state: &AppState, user_id: &UserId) -> Result<Json<LibraryResponse>, ApiError> {
    let connection = state.library.service.connection(user_id).await?;
    Ok(Json(LibraryResponse {
        address: connection.address.value().to_string(),
        username: connection.username,
        counts_plays: connection.counts_plays,
        publishes_stations: connection.publishes_stations,
        song_count: state.library.tracks.tracks(user_id).await?.len(),
        refreshed_at: state.library.tracks.refreshed_at(user_id).await?,
    }))
}
