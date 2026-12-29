use axum::extract::DefaultBodyLimit;
use axum::http::HeaderValue;
use axum::http::StatusCode;
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use tower_governor::GovernorError;
use tower_governor::governor::GovernorConfigBuilder;
use tower_governor::{GovernorLayer, key_extractor::SmartIpKeyExtractor};
use tower_http::cors::{AllowHeaders, AllowOrigin, Any, CorsLayer};
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_scalar::{Scalar, Servable};

use crate::errors::{INTERNAL_ERROR, NOT_FOUND, TOO_MANY_REQUESTS, refuse};
use crate::handlers::{auth, library, server, station_list, stations, users};
use crate::listening::{handle_listen, handle_probe, handle_station_list};
use crate::openapi::ApiDoc;
use crate::state::AppState;

pub fn build_router(state: AppState) -> Router {
    let cors = build_cors(&state.server.cors);
    let body_limit = DefaultBodyLimit::max(state.server.max_body_size);
    let answered_here = Router::new()
        .nest(
            "/api",
            Router::new()
                .nest("/v1", api_routes())
                .fallback(no_such_endpoint),
        )
        .route("/health", get(health))
        .route("/openapi.json", get(openapi_json))
        .merge(Scalar::with_url("/docs", ApiDoc::openapi()));

    rate_limited(answered_here, &state.server.rate_limit)
        .fallback_service(crate::spa::serve_spa(&state.server.spa_dir))
        .layer(body_limit)
        .layer(TraceLayer::new_for_http())
        .merge(listening_routes())
        .layer(cors)
        .with_state(state)
}

fn listening_routes() -> Router<AppState> {
    Router::new()
        .route("/listen/{file}", get(handle_listen).head(handle_probe))
        .route("/playlist/{file}", get(handle_station_list))
}

const ONE_SECOND_IN_MILLIS: u64 = 1000;

pub fn replenish_interval_millis(requests_per_second: u64) -> u64 {
    (ONE_SECOND_IN_MILLIS / requests_per_second.max(1)).max(1)
}

pub fn rate_limited<S>(router: Router<S>, config: &config::RateLimitConfig) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    if !config.enabled {
        tracing::warn!("rate limiting is switched off, so any client may poll as fast as it likes");

        return router;
    }

    match config.trust_forwarded_for {
        true => keyed_by_forwarded_ip(router, config),
        false => keyed_by_peer_ip(router, config),
    }
}

fn keyed_by_forwarded_ip<S>(router: Router<S>, config: &config::RateLimitConfig) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let built = GovernorConfigBuilder::default()
        .per_millisecond(replenish_interval_millis(config.requests_per_second))
        .burst_size(config.burst)
        .key_extractor(SmartIpKeyExtractor)
        .finish();

    match built {
        Some(governor) => router.route_layer(GovernorLayer::new(governor).error_handler(slow_down)),
        None => unusable(router),
    }
}

fn keyed_by_peer_ip<S>(router: Router<S>, config: &config::RateLimitConfig) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let built = GovernorConfigBuilder::default()
        .per_millisecond(replenish_interval_millis(config.requests_per_second))
        .burst_size(config.burst)
        .finish();

    match built {
        Some(governor) => router.route_layer(GovernorLayer::new(governor).error_handler(slow_down)),
        None => unusable(router),
    }
}

fn unusable<S>(router: Router<S>) -> Router<S> {
    tracing::error!("the configured rate limit is not usable, so none is applied");

    router
}

fn slow_down(error: GovernorError) -> axum::response::Response {
    let (status, code, message) = match error {
        GovernorError::TooManyRequests { .. } => (
            StatusCode::TOO_MANY_REQUESTS,
            TOO_MANY_REQUESTS,
            "too many requests: slow down and try again shortly".to_string(),
        ),
        GovernorError::UnableToExtractKey => (
            StatusCode::INTERNAL_SERVER_ERROR,
            INTERNAL_ERROR,
            "the caller could not be identified for rate limiting".to_string(),
        ),
        GovernorError::Other { msg, .. } => (
            StatusCode::INTERNAL_SERVER_ERROR,
            INTERNAL_ERROR,
            msg.unwrap_or_else(|| "rate limiting failed".to_string()),
        ),
    };

    refuse(status, code, message)
}

async fn no_such_endpoint() -> axum::response::Response {
    refuse(
        StatusCode::NOT_FOUND,
        NOT_FOUND,
        "there is no such endpoint, see /docs",
    )
}

async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

fn build_cors(config: &config::CorsConfig) -> CorsLayer {
    let layer = CorsLayer::new()
        .allow_methods(Any)
        .allow_headers(AllowHeaders::mirror_request())
        .expose_headers(Any);

    if config.allow_any_origin {
        return layer.allow_origin(Any);
    }

    let origins: Vec<HeaderValue> = config
        .allowed_origins
        .iter()
        .filter_map(|o| o.parse().ok())
        .collect();

    layer.allow_origin(AllowOrigin::list(origins))
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

fn api_routes() -> Router<AppState> {
    Router::new()
        .route("/server", get(server::handle_info))
        .nest("/auth", auth_routes())
        .nest("/users", user_routes())
        .nest("/library", library_routes())
        .nest("/stations", station_routes())
        .route(
            "/station-list",
            get(station_list::handle_get).post(station_list::handle_replace),
        )
}

fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/login", post(auth::handle_login))
        .route("/refresh", post(auth::handle_refresh))
        .route("/logout", post(auth::handle_logout))
}

fn user_routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(users::handle_register))
        .route("/me", get(users::handle_get_profile))
        .route("/me/password", patch(users::handle_change_password))
}

fn library_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/",
            get(library::handle_get)
                .put(library::handle_connect)
                .delete(library::handle_disconnect),
        )
        .route("/refresh", post(library::handle_refresh))
        .route("/settings", patch(library::handle_settings))
        .route("/options", get(library::handle_options))
        .route("/favourites", get(library::handle_favourites))
        .route(
            "/favourites/{id}",
            put(library::handle_add_favourite).delete(library::handle_remove_favourite),
        )
}

fn station_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/",
            get(stations::handle_list).post(stations::handle_create),
        )
        .route("/preview", post(stations::handle_preview))
        .route(
            "/{id}",
            get(stations::handle_get)
                .put(stations::handle_update)
                .delete(stations::handle_delete),
        )
        .route("/{id}/history", get(stations::handle_history))
        .route("/{id}/links/{kind}", post(stations::handle_replace_link))
}
