use axum::extract::FromRequestParts;
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};

use domain::user::UserId;

use crate::errors::{UNAUTHORIZED, refuse};
use crate::state::AppState;

pub struct SessionUser(pub UserId);

pub struct NotSignedIn;

impl IntoResponse for NotSignedIn {
    fn into_response(self) -> Response {
        refuse(
            StatusCode::UNAUTHORIZED,
            UNAUTHORIZED,
            "sign in to use this",
        )
    }
}

impl FromRequestParts<AppState> for SessionUser {
    type Rejection = NotSignedIn;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = bearer_token(parts).ok_or(NotSignedIn)?;
        let user_id = state
            .auth
            .auth_service
            .validate_token(token)
            .await
            .map_err(|_| NotSignedIn)?;
        Ok(Self(user_id))
    }
}

fn bearer_token(parts: &Parts) -> Option<&str> {
    parts
        .headers
        .get(AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}
