use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use api_types::requests::{ChangePasswordRequest, RegisterRequest};
use api_types::responses::{ErrorResponse, UserResponse};
use application::user::use_cases::{change_password, get_profile, register};

use crate::errors::ApiError;
use crate::extractors::{Body, SessionUser};
use crate::state::AppState;

#[utoipa::path(post, path = "/api/v1/users/register",
    operation_id = "register", summary = "Create an account", tag = "users",
    request_body = RegisterRequest,
    responses((status = 201, body = UserResponse),
        (status = 403, description = "Sign-up is closed", body = ErrorResponse),
        (status = 409, description = "Already taken", body = ErrorResponse)))]
pub async fn handle_register(
    State(state): State<AppState>,
    Body(body): Body<RegisterRequest>,
) -> Result<(StatusCode, Json<UserResponse>), ApiError> {
    let deps = register::Deps {
        user_command: state.auth.user_command,
        user_query: state.auth.user_query,
        password_hasher: state.auth.password_hasher,
        allow_registration: state.auth.config.allow_registration,
    };
    let user = register::execute(body.into_command()?, &deps).await?;
    Ok((StatusCode::CREATED, Json(user.into())))
}

#[utoipa::path(get, path = "/api/v1/users/me",
    operation_id = "getProfile", summary = "The signed-in account", tag = "users", security(("bearer" = [])),
    responses((status = 200, body = UserResponse),
        (status = 401, description = "Not signed in", body = ErrorResponse)))]
pub async fn handle_get_profile(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
) -> Result<Json<UserResponse>, ApiError> {
    let deps = get_profile::Deps {
        user_query: state.auth.user_query,
    };
    let user = get_profile::execute(user_id, &deps).await?;
    Ok(Json(user.into()))
}

#[utoipa::path(patch, path = "/api/v1/users/me/password",
    operation_id = "changePassword", summary = "Change the password", tag = "users",
    security(("bearer" = [])), request_body = ChangePasswordRequest,
    responses((status = 204, description = "Password changed"),
        (status = 401, description = "Wrong current password", body = ErrorResponse)))]
pub async fn handle_change_password(
    State(state): State<AppState>,
    SessionUser(user_id): SessionUser,
    Body(body): Body<ChangePasswordRequest>,
) -> Result<StatusCode, ApiError> {
    let deps = change_password::Deps {
        user_command: state.auth.user_command,
        user_query: state.auth.user_query,
        password_hasher: state.auth.password_hasher,
        refresh_sessions: state.auth.refresh_session_command,
    };
    change_password::execute(body.into_command(user_id)?, &deps).await?;
    Ok(StatusCode::NO_CONTENT)
}
