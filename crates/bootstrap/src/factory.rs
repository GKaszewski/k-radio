use std::path::{Path, PathBuf};
use std::sync::Arc;

use application::broadcast::{Broadcaster, BroadcasterDeps};
use application::library::{Favourites, LibraryService, LibraryServiceDeps};
use application::plays::PlayReporter;
use application::station::{StationDirectory, StationList, StationService, StationServiceDeps};
use auth::{Argon2PasswordHasher, JwtAuthService, RandomLinkSecret};
use charts::Hot100Chart;
use config::{AppConfig, ChartConfig};
use crypto::ChaChaCredentialCipher;
use domain::ports::ChartPort;
use ffmpeg::FfmpegEngine;
use http_axum::{AppState, AuthState, LibraryState, build_router};
use sqlite::repositories::{
    SqliteAiringLog, SqliteLibraryRepository, SqliteListeningLinkRepository, SqlitePlayQueue,
    SqliteRefreshSessionCommandRepository, SqliteRefreshSessionQueryRepository,
    SqliteStationListLinkRepository, SqliteStationRepository, SqliteUserCommandRepository,
    SqliteUserQueryRepository,
};
use subsonic::SubsonicClient;

use crate::maintenance::Maintenance;
use crate::system::{SystemClock, SystemRandom};

const DATABASE_FILE: &str = "k-radio.db";
const CHART_FILE: &str = "hot-100.json";
const SONG_FOLDER: &str = "songs-on-air";
const MISSING_KEY: &str =
    "storage.credential_encryption_key must be set, for example with: openssl rand -base64 32";

type StartupError = Box<dyn std::error::Error>;

pub struct App {
    pub router: axum::Router,
    pub broadcaster: Arc<Broadcaster>,
    pub maintenance: Maintenance,
}

pub async fn build(config: AppConfig) -> Result<App, StartupError> {
    let data_dir = PathBuf::from(&config.storage.data_dir);
    std::fs::create_dir_all(&data_dir)?;
    let song_folder = emptied_song_folder(&data_dir)?;
    let database_url = config
        .storage
        .database_url
        .clone()
        .unwrap_or_else(|| format!("sqlite://{}", data_dir.join(DATABASE_FILE).display()));
    let pool = sqlite::create_pool(&database_url).await?;
    sqlite::run_migrations(&pool).await?;

    let key = config.storage.credential_encryption_key.as_deref();
    let cipher = Arc::new(ChaChaCredentialCipher::new(key.ok_or(MISSING_KEY)?)?);
    let music = Arc::new(SubsonicClient::new()?);
    let libraries = Arc::new(SqliteLibraryRepository::new(pool.clone()));
    let stations = Arc::new(SqliteStationRepository::new(pool.clone()));
    let links = Arc::new(SqliteListeningLinkRepository::new(pool.clone()));
    let airings = Arc::new(SqliteAiringLog::new(pool.clone()));
    let plays = Arc::new(SqlitePlayQueue::new(pool.clone()));
    let session_command = Arc::new(SqliteRefreshSessionCommandRepository::new(pool.clone()));

    let library = Arc::new(LibraryService::new(LibraryServiceDeps {
        connections: libraries.clone(),
        catalogue: music.clone(),
        tracks: libraries.clone(),
        cipher: cipher.clone(),
        chart: chart(&config.chart, &data_dir)?,
    }));
    let broadcaster = Broadcaster::new(BroadcasterDeps {
        library: library.clone(),
        stations: stations.clone(),
        airings: airings.clone(),
        plays: plays.clone(),
        gains: libraries.clone(),
        audio: music.clone(),
        engine: Arc::new(FfmpegEngine),
        random: Arc::new(SystemRandom),
        clock: Arc::new(SystemClock),
        song_folder,
    });
    let directory = Arc::new(StationDirectory {
        entries: music.clone(),
        stations: stations.clone(),
        station_command: stations.clone(),
        connections: libraries.clone(),
        library: library.clone(),
    });
    let station_service = Arc::new(StationService::new(StationServiceDeps {
        commands: stations.clone(),
        queries: stations,
        link_commands: links.clone(),
        link_queries: links,
        secrets: Arc::new(RandomLinkSecret),
        cipher: cipher.clone(),
        random: Arc::new(SystemRandom),
        library: library.clone(),
        broadcaster: broadcaster.clone(),
        directory: directory.clone(),
        public_url: config.server.public_url.trim_end_matches('/').to_string(),
    }));

    let station_list = Arc::new(StationList {
        links: Arc::new(SqliteStationListLinkRepository::new(pool.clone())),
        secrets: Arc::new(RandomLinkSecret),
        cipher: cipher.clone(),
        stations: station_service.clone(),
        public_url: config.server.public_url.trim_end_matches('/').to_string(),
    });

    let router = build_router(AppState {
        auth: AuthState {
            user_command: Arc::new(SqliteUserCommandRepository::new(pool.clone())),
            user_query: Arc::new(SqliteUserQueryRepository::new(pool.clone())),
            password_hasher: Arc::new(Argon2PasswordHasher),
            auth_service: Arc::new(JwtAuthService::new(&config.auth)?),
            refresh_session_command: session_command.clone(),
            refresh_session_query: Arc::new(SqliteRefreshSessionQueryRepository::new(pool)),
            config: config.auth,
        },
        library: LibraryState {
            connection_command: libraries.clone(),
            connection_query: libraries.clone(),
            catalogue: music.clone(),
            tracks: libraries.clone(),
            cipher,
            service: library.clone(),
            favourites: Arc::new(Favourites {
                source: music.clone(),
                library: library.clone(),
            }),
            directory,
        },
        stations: station_service.clone(),
        station_list,
        broadcaster: broadcaster.clone(),
        server: config.server,
    });
    let maintenance = Maintenance {
        plays: PlayReporter {
            queue: plays,
            reports: music,
            library: library.clone(),
            clock: Arc::new(SystemClock),
        },
        library,
        stations: station_service,
        connections: libraries,
        airings,
        sessions: session_command,
    };

    Ok(App {
        router,
        broadcaster,
        maintenance,
    })
}

fn chart(
    config: &ChartConfig,
    data_dir: &Path,
) -> Result<Option<Arc<dyn ChartPort>>, StartupError> {
    if !config.enabled {
        return Ok(None);
    }
    let saved_copy = data_dir.join(CHART_FILE);
    let chart = Hot100Chart::new(config.source_url.clone(), saved_copy)?;
    Ok(Some(Arc::new(chart)))
}

fn emptied_song_folder(data_dir: &Path) -> std::io::Result<PathBuf> {
    let folder = data_dir.join(SONG_FOLDER);
    if folder.exists() {
        std::fs::remove_dir_all(&folder)?;
    }
    std::fs::create_dir_all(&folder)?;
    Ok(folder)
}
