use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::USER_AGENT;
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use tower_http::services::{ServeDir, ServeFile};

const LONGEST_FILE_NAME: usize = 255;
const LOGGED_CHARACTERS: usize = 40;

pub fn serve_spa(spa_dir: &str) -> Router {
    let files = ServeDir::new(spa_dir).fallback(ServeFile::new(format!("{spa_dir}/index.html")));

    Router::new()
        .fallback_service(files)
        .layer(from_fn(refuse_overlong_paths))
}

async fn refuse_overlong_paths(request: Request, next: Next) -> Response {
    let path = request.uri().path();
    if path.len() <= LONGEST_FILE_NAME {
        return next.run(request).await;
    }

    let start: String = path.chars().take(LOGGED_CHARACTERS).collect();
    tracing::info!(
        start,
        length = path.len(),
        user_agent = ?request.headers().get(USER_AGENT),
        "refused an overlong address"
    );
    StatusCode::NOT_FOUND.into_response()
}
