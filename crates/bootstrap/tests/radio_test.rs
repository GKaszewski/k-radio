use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::extract::{Path, Query, State};
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use reqwest::{Client, Method, StatusCode};
use serde_json::{Value, json};

use config::AppConfig;

const SONG_SECONDS: u32 = 5;
const SONGS: usize = 6;
const FIRST_KEY: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
const SECOND_KEY: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";

#[derive(Clone)]
struct FakeNavidrome {
    folder: PathBuf,
    starred: Arc<Mutex<HashSet<String>>>,
}

async fn navidrome(
    State(server): State<FakeNavidrome>,
    Path(endpoint): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let fields = match endpoint.as_str() {
        "stream" => {
            let file = server.folder.join(format!("{}.flac", query["id"]));
            return ([(CONTENT_TYPE, "audio/flac")], std::fs::read(file).unwrap()).into_response();
        }
        "search3" => {
            let songs: Vec<Value> = (0..SONGS)
                .map(|n| {
                    json!({"id": n.to_string(), "title": format!("Tone {n}"), "year": 1995,
                        "artist": format!("Artist {n}"), "duration": SONG_SECONDS})
                })
                .collect();
            json!({"status": "ok", "searchResult3": {"song": songs}})
        }
        "star" => {
            server.starred.lock().unwrap().insert(query["id"].clone());
            json!({"status": "ok"})
        }
        "unstar" => {
            server.starred.lock().unwrap().remove(&query["id"]);
            json!({"status": "ok"})
        }
        "getStarred2" => {
            let starred = server.starred.lock().unwrap();
            let songs: Vec<Value> = starred.iter().map(|id| json!({"id": id})).collect();
            json!({"status": "ok", "starred2": {"song": songs}})
        }
        _ => json!({"status": "ok"}),
    };
    axum::Json(json!({"subsonic-response": fields})).into_response()
}

async fn serve(router: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let service = router.into_make_service_with_connect_info::<SocketAddr>();
    tokio::spawn(async move { axum::serve(listener, service).await.unwrap() });
    format!("http://{address}")
}

fn make_tones(folder: &std::path::Path) {
    for n in 0..SONGS {
        let tone = format!("sine=frequency={}:duration={SONG_SECONDS}", 300 + 100 * n);
        let status = Command::new("ffmpeg")
            .args(["-loglevel", "error", "-nostdin", "-f", "lavfi", "-i", &tone])
            .arg(folder.join(format!("{n}.flac")))
            .status()
            .unwrap();
        assert!(status.success());
    }
}

struct Radio {
    url: String,
    http: Client,
    token: String,
    _folder: tempfile::TempDir,
    config: AppConfig,
}

impl Radio {
    async fn start() -> Self {
        let folder = tempfile::tempdir().unwrap();
        make_tones(folder.path());
        let library = serve(
            Router::new()
                .route("/rest/{endpoint}", get(navidrome))
                .with_state(FakeNavidrome {
                    folder: folder.path().to_path_buf(),
                    starred: Arc::default(),
                }),
        )
        .await;

        let mut config = AppConfig::default();
        config.storage.data_dir = folder.path().join("data").display().to_string();
        config.storage.credential_encryption_key = Some(FIRST_KEY.into());
        config.auth.jwt_secret = Some("a secret only for this test".into());
        config.server.public_url = "http://radio.test/".into();
        let app = bootstrap::build(config.clone()).await.unwrap();

        let mut radio = Self {
            url: serve(app.router).await,
            http: Client::new(),
            token: String::new(),
            _folder: folder,
            config,
        };
        radio.sign_up().await;
        let connection = json!({"address": library, "username": "me", "password": "secret"});
        let connected = radio.call("PUT", "/library", Some(connection)).await;
        assert_eq!(
            (connected.0, &connected.1["songCount"]),
            (StatusCode::OK, &json!(SONGS))
        );
        radio
    }

    async fn sign_up(&mut self) {
        let account =
            json!({"username": "gabriel", "email": "g@example.com", "password": "long enough"});
        let (status, _) = self.call("POST", "/users/register", Some(account)).await;
        assert_eq!(status, StatusCode::CREATED);
        let login = json!({"identifier": "gabriel", "password": "long enough"});
        let (_, session) = self.call("POST", "/auth/login", Some(login)).await;
        self.token = session["accessToken"].as_str().unwrap().to_string();
    }

    async fn call(&self, method: &str, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        let mut request = self
            .http
            .request(
                method.parse().unwrap(),
                format!("{}/api/v1{path}", self.url),
            )
            .bearer_auth(&self.token);
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await.unwrap();
        (response.status(), response.json().await.unwrap_or_default())
    }

    async fn station(&self) -> Value {
        let rules = json!({"artistRestMinutes": 60, "songRestMinutes": 1440, "firstYear": 1990, "lastYear": 1999});
        let request = json!({"name": "90s", "colour": "red", "rules": rules});
        let (status, station) = self.call("POST", "/stations", Some(request)).await;
        assert_eq!(status, StatusCode::CREATED, "{station}");
        station
    }

    fn local(&self, public: &Value) -> String {
        public
            .as_str()
            .unwrap()
            .replace("http://radio.test", &self.url)
    }
}

#[tokio::test]
async fn a_station_streams_song_after_song_without_a_gap() {
    let radio = Radio::start().await;
    let station = radio.station().await;
    let mut response = radio
        .http
        .get(radio.local(&station["privateUrl"]))
        .send()
        .await
        .unwrap();
    assert_eq!(response.headers()["content-type"], "audio/mpeg");
    assert!(response.headers().get("icy-metaint").is_none());

    let mut mp3 = Vec::new();
    let recording = async {
        while let Some(chunk) = response.chunk().await.unwrap() {
            mp3.extend(chunk);
        }
    };
    let _ = tokio::time::timeout(Duration::from_secs(16), recording).await;

    let file = radio._folder.path().join("recording.mp3");
    std::fs::write(&file, &mp3).unwrap();
    let report = Command::new("ffmpeg")
        .args(["-hide_banner", "-nostdin", "-i"])
        .arg(&file)
        .args(["-af", "silencedetect=noise=-50dB:d=0.1", "-f", "null", "-"])
        .output()
        .unwrap();
    let report = String::from_utf8_lossy(&report.stderr);
    assert!(mp3.len() > 15 * 24_000, "{} bytes", mp3.len());
    assert!(!report.contains("silence_start"), "{report}");
}

#[tokio::test]
async fn players_that_ask_get_song_titles() {
    let radio = Radio::start().await;
    let station = radio.station().await;
    let mut response = radio
        .http
        .get(radio.local(&station["shareUrl"]))
        .header("Icy-MetaData", "1")
        .send()
        .await
        .unwrap();
    assert_eq!(response.headers()["icy-metaint"], "16000");
    assert_eq!(response.headers()["icy-name"], "90s");
    let mut received = Vec::new();
    while received.len() < 20_000 {
        received.extend(response.chunk().await.unwrap().unwrap());
    }
    let title = String::from_utf8_lossy(&received[16_001..16_030]).to_string();
    assert!(title.starts_with("StreamTitle='Artist "), "{title}");
}

#[tokio::test]
async fn strangers_get_nothing() {
    let radio = Radio::start().await;
    let station = radio.station().await;
    let id = station["id"].as_str().unwrap();
    let stranger = Client::new();
    for path in [
        "/stations",
        &format!("/stations/{id}"),
        "/library",
        "/library/options",
    ] {
        let response = stranger
            .get(format!("{}/api/v1{path}", radio.url))
            .send()
            .await;
        assert_eq!(
            response.unwrap().status(),
            StatusCode::UNAUTHORIZED,
            "{path}"
        );
    }
    let guess = stranger
        .get(format!("{}/listen/guess.mp3", radio.url))
        .send()
        .await
        .unwrap();
    assert_eq!(guess.status(), StatusCode::NOT_FOUND);
    let account =
        json!({"username": "stranger", "email": "s@example.com", "password": "long enough"});
    let (status, _) = radio.call("POST", "/users/register", Some(account)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(radio.call("GET", "/server", None).await.1 == json!({"isRegistrationOpen": false}));
}

#[tokio::test]
async fn an_impossible_station_is_explained() {
    let radio = Radio::start().await;
    let rules = json!({"artistRestMinutes": 60, "songRestMinutes": 1440, "firstYear": 1950, "lastYear": 1951});
    let (_, preview) = radio
        .call("POST", "/stations/preview", Some(rules.clone()))
        .await;
    assert_eq!(preview["songCount"], 0);
    let request = json!({"name": "50s", "colour": "red", "rules": rules});
    let (status, body) = radio.call("POST", "/stations", Some(request)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("no songs")
    );
}

#[tokio::test]
async fn after_losing_the_key_stations_are_still_listed_and_links_can_be_replaced() {
    let mut radio = Radio::start().await;
    let station = radio.station().await;
    radio.config.storage.credential_encryption_key = Some(SECOND_KEY.into());
    let app = bootstrap::build(radio.config.clone()).await.unwrap();
    radio.url = serve(app.router).await;

    let (status, listed) = radio.call("GET", "/stations", None).await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    assert_eq!(listed[0]["privateUrl"], Value::Null);
    let path = format!(
        "/stations/{}/links/private",
        station["id"].as_str().unwrap()
    );
    assert_eq!(radio.call("POST", &path, None).await.0, StatusCode::OK);
    let (_, listed) = radio.call("GET", "/stations", None).await;
    assert!(listed[0]["privateUrl"].is_string());
}

#[tokio::test]
async fn the_song_on_air_can_be_a_favourite_and_shows_in_the_history() {
    let radio = Radio::start().await;
    let station = radio.station().await;
    let song = station["onAir"]["trackId"].as_str().unwrap();
    let path = format!("/library/favourites/{song}");
    assert_eq!(
        radio.call("GET", "/library/favourites", None).await.1,
        json!([])
    );
    assert_eq!(
        radio.call("PUT", &path, None).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        radio.call("GET", "/library/favourites", None).await.1,
        json!([song])
    );
    assert_eq!(
        radio.call("DELETE", &path, None).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        radio.call("GET", "/library/favourites", None).await.1,
        json!([])
    );

    let path = format!("/stations/{}/history", station["id"].as_str().unwrap());
    let (_, history) = radio.call("GET", &path, None).await;
    let songs = history.as_array().unwrap();
    assert!(
        songs.iter().any(|airing| airing["trackId"] == song),
        "{history}"
    );
}

#[tokio::test]
async fn disconnecting_keeps_the_stations_and_takes_them_off_air() {
    let radio = Radio::start().await;
    radio.station().await;
    let gone = radio.call("DELETE", "/library", None).await.0;
    assert_eq!(gone, StatusCode::NO_CONTENT);
    assert_eq!(
        radio.call("GET", "/library", None).await.0,
        StatusCode::NOT_FOUND
    );
    let (_, stations) = radio.call("GET", "/stations", None).await;
    assert_eq!(stations.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn other_apps_can_use_the_api_from_any_website() {
    let radio = Radio::start().await;
    let origin = "https://player.example";
    let preflight = radio
        .http
        .request(Method::OPTIONS, format!("{}/api/v1/stations", radio.url))
        .header("origin", origin)
        .header("access-control-request-method", "GET")
        .header("access-control-request-headers", "authorization")
        .send()
        .await
        .unwrap();
    let allowed = preflight.headers();
    assert_eq!(allowed["access-control-allow-origin"], "*");
    assert_eq!(allowed["access-control-allow-headers"], "authorization");

    let (status, body) = radio.call("GET", "/no-such-thing", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "NOT_FOUND");
}

#[tokio::test]
async fn the_api_description_is_complete() {
    let radio = Radio::start().await;
    let page = radio.http.get(format!("{}/docs", radio.url));
    assert_eq!(page.send().await.unwrap().status(), StatusCode::OK);

    let request = radio.http.get(format!("{}/openapi.json", radio.url));
    let described: Value = request.send().await.unwrap().json().await.unwrap();
    let paths = described["paths"].as_object().unwrap();
    assert!(paths.contains_key("/listen/{file}"));

    let operations: Vec<&Value> = paths
        .values()
        .flat_map(|path| path.as_object().unwrap().values())
        .collect();
    let ids: HashSet<&str> = operations
        .iter()
        .map(|operation| operation["operationId"].as_str().unwrap())
        .collect();
    assert_eq!(ids.len(), operations.len());
    assert!(operations.iter().all(|it| it["summary"].is_string()));
}

#[tokio::test]
async fn one_playlist_link_holds_every_station() {
    let radio = Radio::start().await;
    let station = radio.station().await;
    let (_, none) = radio.call("GET", "/station-list", None).await;
    assert_eq!(none["url"], Value::Null);

    let (status, link) = radio.call("POST", "/station-list", None).await;
    assert_eq!(status, StatusCode::OK);
    let (_, shown) = radio.call("GET", "/station-list", None).await;
    assert_eq!(shown["url"], link["url"]);

    let request = radio.http.get(radio.local(&link["url"]));
    let response = request.send().await.unwrap();
    let kind = &response.headers()["content-type"];
    assert_eq!(kind, "audio/x-mpegurl; charset=utf-8");
    let expected = format!(
        "#EXTM3U\n#EXTINF:-1,90s\n{}\n",
        station["privateUrl"].as_str().unwrap()
    );
    assert_eq!(response.text().await.unwrap(), expected);

    let wrong = radio.http.get(format!("{}/playlist/guess.m3u", radio.url));
    assert_eq!(wrong.send().await.unwrap().status(), StatusCode::NOT_FOUND);
}
