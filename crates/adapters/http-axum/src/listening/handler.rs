use std::convert::Infallible;
use std::time::Duration;

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, RETRY_AFTER};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use bytes::Bytes;
use futures_util::stream;
use tokio::sync::mpsc;

use api_types::responses::ErrorResponse;
use application::broadcast::Listener;
use domain::errors::DomainError;
use domain::timeline::Airing;

use crate::errors::ApiError;
use crate::state::AppState;

use super::icy::IcyWeaver;

const EXTENSION: &str = ".mp3";
const TITLE_INTERVAL: usize = 16_000;
const WAITING_CHUNKS: usize = 8;
const STALLED_AFTER: Duration = Duration::from_secs(10);
const TRY_AGAIN_SECONDS: HeaderValue = HeaderValue::from_static("60");

#[utoipa::path(get, path = "/listen/{file}", tag = "listening",
    operation_id = "listen", summary = "The endless MP3 stream of a station",
    description = "The address is the station's privateUrl or shareUrl. It needs no token. \
        Send `Icy-MetaData: 1` to get song titles inside the stream.",
    params(("file" = String, Path, description = "The secret of the link, ending in .mp3"),
        ("icy-metadata" = Option<String>, Header, description = "1 asks for song titles")),
    responses((status = 200, description = "MP3 audio without an end", content_type = "audio/mpeg",
            body = Vec<u8>),
        (status = 404, description = "No such link", body = ErrorResponse),
        (status = 503, description = "The station is off air, try again later")))]
pub async fn handle_listen(
    State(state): State<AppState>,
    Path(file): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let secret = file
        .strip_suffix(EXTENSION)
        .ok_or_else(|| DomainError::NotFound("station not found".into()))?;
    let (station, listener) = state.stations.listen(secret).await?;
    let Some(listener) = listener else {
        return Ok(off_air());
    };

    let weaver = wants_titles(&headers).then(|| IcyWeaver::new(TITLE_INTERVAL));
    let has_titles = weaver.is_some();
    let mut response = stream_response(listener, weaver);
    let headers = response.headers_mut();
    headers.extend(stream_headers());
    if let Ok(name) = HeaderValue::from_bytes(station.name.value().as_bytes()) {
        headers.insert("icy-name", name);
    }
    if has_titles {
        headers.insert("icy-metaint", HeaderValue::from(TITLE_INTERVAL));
    }
    Ok(response)
}

pub async fn handle_probe() -> impl IntoResponse {
    stream_headers()
}

fn stream_headers() -> HeaderMap {
    HeaderMap::from_iter([
        (CONTENT_TYPE, HeaderValue::from_static("audio/mpeg")),
        (CACHE_CONTROL, HeaderValue::from_static("no-store")),
    ])
}

fn wants_titles(headers: &HeaderMap) -> bool {
    headers
        .get("icy-metadata")
        .is_some_and(|value| value.as_bytes() == b"1")
}

fn off_air() -> Response {
    let mut response = (StatusCode::SERVICE_UNAVAILABLE, "this station is off air").into_response();
    response
        .headers_mut()
        .insert(RETRY_AFTER, TRY_AGAIN_SECONDS);
    response
}

fn stream_response(listener: Listener, weaver: Option<IcyWeaver>) -> Response {
    let (sender, receiver) = mpsc::channel(WAITING_CHUNKS);
    tokio::spawn(forward(listener, weaver, sender));
    let chunks = stream::unfold(receiver, |mut receiver| async move {
        let chunk = receiver.recv().await?;
        Some((Ok::<Bytes, Infallible>(chunk), receiver))
    });
    Body::from_stream(chunks).into_response()
}

async fn forward(
    mut listener: Listener,
    mut weaver: Option<IcyWeaver>,
    player: mpsc::Sender<Bytes>,
) {
    loop {
        let chunk = tokio::select! {
            () = player.closed() => return,
            chunk = listener.next() => chunk,
        };
        let Some(chunk) = chunk else { return };
        let chunk = match weaver.as_mut() {
            Some(weaver) => weaver.weave(chunk, &title(listener.on_air())),
            None => chunk,
        };
        if player.send_timeout(chunk, STALLED_AFTER).await.is_err() {
            return;
        }
    }
}

fn title(on_air: Option<Airing>) -> String {
    on_air
        .map(|airing| format!("{} - {}", airing.track.artist, airing.track.title))
        .unwrap_or_default()
}
