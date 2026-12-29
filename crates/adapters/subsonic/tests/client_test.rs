use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::extract::{Path, Query, State};
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use axum::routing::get;

use domain::errors::DomainError;
use domain::library::{LibraryAddress, LibraryLogin, PlaylistId};
use domain::ports::{
    FavouritesPort, MusicCataloguePort, PlayReportPort, SongAudioPort, StationDirectoryPort,
};
use domain::track::{Gain, Genre, TrackId};
use subsonic::SubsonicClient;

type Requests = Arc<Mutex<Vec<(String, HashMap<String, String>)>>>;

async fn answer(
    State(requests): State<Requests>,
    Path(endpoint): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let id = query.get("id").cloned().unwrap_or_default();
    let offset = query.get("songOffset").cloned().unwrap_or_default();
    let user = query.get("u").cloned().unwrap_or_default();
    requests.lock().unwrap().push((endpoint.clone(), query));

    if user == "stranger" {
        return failed(40, "Wrong username or password");
    }
    match (endpoint.as_str(), id.as_str()) {
        ("search3", _) => ok(&format!(
            r#""searchResult3":{{"song":[{}]}}"#,
            songs(&offset)
        )),
        ("stream", "gone") => failed(70, "data not found"),
        ("stream", _) => ([(CONTENT_TYPE, "audio/flac")], "fLaC-bytes").into_response(),
        ("getPlaylist", _) => ok(r#""playlist":{"id":"p","entry":[{"id":"a"},{"id":"b"}]}"#),
        ("getStarred2", _) => {
            ok(r#""starred2":{"song":[{"id":"a"},{"id":"b"}],"album":[{"id":"z"}]}"#)
        }
        ("getUser", _) => ok(r#""user":{"adminRole":true}"#),
        ("getInternetRadioStations", _) => ok(r#""internetRadioStations":{"internetRadioStation":[
                {"id":"r0","name":"Other","streamUrl":"http://other"},
                {"id":"r1","name":"90s","streamUrl":"http://radio/listen/x.mp3"}]}"#),
        _ => ok(r#""version":"1.16.1""#),
    }
}

fn songs(offset: &str) -> String {
    let song = |id: &str| format!(r#"{{"id":"{id}","title":"T","duration":10}}"#);
    match offset {
        "0" => {
            let detailed = r#"{"id":"a1","title":"Kiss Me","artist":"Sixpence & Friend",
                "artists":[{"id":"x","name":"Sixpence"},{"id":"y","name":"Friend"}],
                "album":"Sixpence","year":1997,"genre":"Pop","genres":[{"name":"Pop"},{"name":"Rock"}],
                "duration":208,"replayGain":{"trackGain":-8.66}}"#;
            let rest = (1..500).map(|n| song(&n.to_string()));
            std::iter::once(detailed.to_string())
                .chain(rest)
                .collect::<Vec<_>>()
                .join(",")
        }
        _ => [song("x"), song("y"), song("z")].join(","),
    }
}

fn ok(fields: &str) -> Response {
    json(format!(
        r#"{{"subsonic-response":{{"status":"ok",{fields}}}}}"#
    ))
}

fn failed(code: u32, message: &str) -> Response {
    json(format!(
        r#"{{"subsonic-response":{{"status":"failed","error":{{"code":{code},"message":"{message}"}}}}}}"#
    ))
}

fn json(body: String) -> Response {
    ([(CONTENT_TYPE, "application/json")], body).into_response()
}

async fn server() -> (LibraryLogin, Requests) {
    let requests = Requests::default();
    let router = Router::new()
        .route("/rest/{endpoint}", get(answer))
        .with_state(requests.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}/", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (login(&address), requests)
}

fn login(address: &str) -> LibraryLogin {
    LibraryLogin {
        address: LibraryAddress::new(address).unwrap(),
        username: "listener".into(),
        password: "hunter2".into(),
    }
}

fn client() -> SubsonicClient {
    SubsonicClient::new().unwrap()
}

#[tokio::test]
async fn reads_every_page_with_all_details() {
    let (login, requests) = server().await;
    let tracks = client().all_tracks(&login).await.unwrap();
    assert_eq!((tracks.len(), requests.lock().unwrap().len()), (503, 2));
    let first = &tracks[0];
    assert_eq!(first.credited_artists, ["Sixpence", "Friend"]);
    assert_eq!(first.genres, [Genre::new("Pop"), Genre::new("Rock")]);
    assert_eq!(
        (first.year, first.gain),
        (Some(1997), Some(Gain::new(-8.66)))
    );
    assert_eq!(first.duration, Duration::from_secs(208));
    assert_eq!((tracks[1].year, tracks[1].gain), (None, None));
}

#[tokio::test]
async fn never_sends_the_password() {
    let (login, requests) = server().await;
    client().check(&login).await.unwrap();
    let requests = requests.lock().unwrap();
    assert!(
        requests[0]
            .1
            .values()
            .all(|value| !value.contains("hunter2"))
    );
}

#[tokio::test]
async fn a_wrong_login_is_the_users_mistake() {
    let (mut login, _) = server().await;
    login.username = "stranger".into();
    let error = client().check(&login).await.unwrap_err();
    assert!(matches!(error, DomainError::InvalidInput(_)));
}

#[tokio::test]
async fn saves_song_audio() {
    let (login, _) = server().await;
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("song");
    client()
        .fetch(&login, &TrackId::new("a"), &file)
        .await
        .unwrap();
    assert_eq!(std::fs::read(file).unwrap(), b"fLaC-bytes");
}

#[tokio::test]
async fn an_error_message_is_not_saved_as_audio() {
    let (login, _) = server().await;
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("song");
    let error = client()
        .fetch(&login, &TrackId::new("gone"), &file)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("data not found"));
    assert!(!file.exists());
}

#[tokio::test]
async fn reads_playlist_songs() {
    let (login, _) = server().await;
    let ids = client()
        .playlist_tracks(&login, &PlaylistId::new("p"))
        .await
        .unwrap();
    assert_eq!(ids, [TrackId::new("a"), TrackId::new("b")].into());
}

#[tokio::test]
async fn reports_when_a_song_was_heard() {
    let (login, requests) = server().await;
    let heard_at = "2026-12-29T12:00:00Z".parse().unwrap();
    client()
        .report(&login, &TrackId::new("a"), heard_at)
        .await
        .unwrap();
    let requests = requests.lock().unwrap();
    let (endpoint, query) = &requests[0];
    assert_eq!((endpoint.as_str(), query["id"].as_str()), ("scrobble", "a"));
    assert_eq!(query["time"], "1798545600000");
    assert_eq!(query["submission"], "true");
}

#[tokio::test]
async fn finds_the_station_it_added() {
    let (login, _) = server().await;
    assert!(client().may_edit(&login).await.unwrap());
    let id = client()
        .add(&login, "90s", "http://radio/listen/x.mp3")
        .await
        .unwrap();
    assert_eq!(id.0, "r1");
}

#[tokio::test]
async fn errors_do_not_contain_the_login() {
    let error = client()
        .check(&login("http://127.0.0.1:9"))
        .await
        .unwrap_err()
        .to_string();
    assert!(
        !error.contains("listener") && !error.contains("t=") && !error.contains("127.0.0.1"),
        "{error}"
    );
}

#[tokio::test]
async fn favourites_are_songs_only_and_can_be_marked_and_unmarked() {
    let (login, requests) = server().await;
    let favourites = client().favourites(&login).await.unwrap();
    assert_eq!(favourites, [TrackId::new("a"), TrackId::new("b")].into());

    let song = TrackId::new("c");
    client().mark(&login, &song, true).await.unwrap();
    client().mark(&login, &song, false).await.unwrap();
    let requests = requests.lock().unwrap();
    let sent = |at: usize| (requests[at].0.as_str(), requests[at].1["id"].as_str());
    assert_eq!((sent(1), sent(2)), (("star", "c"), ("unstar", "c")));
}
