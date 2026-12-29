use axum::Json;
use axum::extract::State;

use api_types::responses::ServerResponse;
use application::user::use_cases::register;

use crate::errors::ApiError;
use crate::state::AppState;

#[utoipa::path(get, path = "/api/v1/server",
    operation_id = "getServer", summary = "Whether this server takes new accounts", tag = "server",
    responses((status = 200, body = ServerResponse)))]
pub async fn handle_info(State(state): State<AppState>) -> Result<Json<ServerResponse>, ApiError> {
    let users = state.auth.user_query.as_ref();
    let is_registration_open =
        register::is_open(users, state.auth.config.allow_registration).await?;
    Ok(Json(ServerResponse {
        is_registration_open,
    }))
}
