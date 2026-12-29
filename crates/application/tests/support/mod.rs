#![allow(dead_code)]

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use chrono::{DateTime, Utc};
use tokio::sync::mpsc;
use tokio::time::Instant;

use application::broadcast::{Broadcaster, BroadcasterDeps, Listener};
use application::library::{LibraryService, LibraryServiceDeps};
use application::plays::PlayReporter;
use application::station::{StationDirectory, StationDraft, StationService, StationServiceDeps};
use domain::chart::{ChartEntry, ChartMonth};
use domain::errors::DomainError;
use domain::library::{CredentialCipher, LibraryAddress, LibraryConnection};
use domain::ports::{
    AudioEnginePort, ChartPort, ClockPort, EncodedSourcePort, PcmSinkPort, PcmSourcePort,
};
use domain::station::{Station, StationColour, StationName, StationRules};
use domain::testing::{FakeCipher, FakeLibrary, FakeLinkSecrets, FixedRandom, InMemoryStore};
use domain::track::{Gain, Track};
use domain::user::UserId;

pub const CHUNK: usize = 17_640;
pub const CHUNKS_PER_SECOND: usize = 10;

pub struct TestClock(Instant);

impl ClockPort for TestClock {
    fn now(&self) -> DateTime<Utc> {
        let noon: DateTime<Utc> = "2026-12-29T12:00:00Z".parse().unwrap();
        noon + self.0.elapsed()
    }
}

#[derive(Default)]
pub struct FakeEngine {
    pub encoders: AtomicUsize,
    pub measured: AtomicUsize,
    pub songs_are_empty: bool,
}

struct FakePcm {
    marker: u8,
    chunks_left: usize,
}

#[async_trait::async_trait]
impl PcmSourcePort for FakePcm {
    async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, DomainError> {
        if self.chunks_left == 0 {
            return Ok(None);
        }
        self.chunks_left -= 1;
        Ok(Some(vec![self.marker; CHUNK]))
    }
}

struct Passthrough(mpsc::UnboundedSender<Vec<u8>>);

#[async_trait::async_trait]
impl PcmSinkPort for Passthrough {
    async fn write(&mut self, pcm: &[u8]) -> Result<(), DomainError> {
        self.0
            .send(pcm.to_vec())
            .map_err(|_| DomainError::Unavailable("encoder closed".into()))
    }
}

struct Encoded(mpsc::UnboundedReceiver<Vec<u8>>);

#[async_trait::async_trait]
impl EncodedSourcePort for Encoded {
    async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, DomainError> {
        Ok(self.0.recv().await)
    }
}

#[async_trait::async_trait]
impl AudioEnginePort for FakeEngine {
    fn decode(
        &self,
        file: &Path,
        start_at: Duration,
        _: Gain,
    ) -> Result<Box<dyn PcmSourcePort>, DomainError> {
        let id = std::fs::read_to_string(file).unwrap();
        let (marker, seconds) = id.split_once(':').unwrap();
        let left = Duration::from_secs(seconds.parse().unwrap()).saturating_sub(start_at);
        let chunks_left = left.as_millis() as usize * CHUNKS_PER_SECOND / 1000;
        Ok(Box::new(FakePcm {
            marker: marker.parse().unwrap(),
            chunks_left: if self.songs_are_empty { 0 } else { chunks_left },
        }))
    }

    fn encode(&self) -> Result<(Box<dyn PcmSinkPort>, Box<dyn EncodedSourcePort>), DomainError> {
        self.encoders.fetch_add(1, Ordering::SeqCst);
        let (sender, receiver) = mpsc::unbounded_channel();
        Ok((Box::new(Passthrough(sender)), Box::new(Encoded(receiver))))
    }

    async fn measure_gain(&self, _: &Path) -> Result<Gain, DomainError> {
        self.measured.fetch_add(1, Ordering::SeqCst);
        Ok(Gain::new(-5.0))
    }
}

struct FakeChart;

#[async_trait::async_trait]
impl ChartPort for FakeChart {
    async fn entries(&self) -> Result<Vec<ChartEntry>, DomainError> {
        Ok(vec![ChartEntry {
            title: "Song 1:200".into(),
            artist: "Artist 1".into(),
            best_by_month: vec![(ChartMonth::new(1998, 7).unwrap(), 3)],
        }])
    }
}

pub struct World {
    pub user: UserId,
    pub store: Arc<InMemoryStore>,
    pub music: Arc<FakeLibrary>,
    pub engine: Arc<FakeEngine>,
    pub library: Arc<LibraryService>,
    pub broadcaster: Arc<Broadcaster>,
    pub service: StationService,
    pub reporter: PlayReporter,
    pub directory: Arc<StationDirectory>,
    pub folder: tempfile::TempDir,
}

pub fn song(marker: u8, seconds: u64) -> Track {
    domain::testing::track(
        &format!("{marker}:{seconds}"),
        &format!("Artist {marker}"),
        seconds,
    )
}

pub fn world(tracks: Vec<Track>) -> World {
    world_with(tracks, FakeEngine::default(), FakeLibrary::default())
}

pub fn world_with(tracks: Vec<Track>, engine: FakeEngine, music: FakeLibrary) -> World {
    let user = UserId::generate();
    let store = Arc::new(InMemoryStore::default());
    let music = Arc::new(music);
    let engine = Arc::new(engine);
    let clock = Arc::new(TestClock(Instant::now()));
    let folder = tempfile::tempdir().unwrap();

    *music.tracks.lock().unwrap() = tracks.clone();
    store
        .tracks
        .lock()
        .unwrap()
        .insert(user.clone(), (Utc::now(), tracks));
    let address = LibraryAddress::new("http://music.test").unwrap();
    let password = FakeCipher.encrypt(b"password").unwrap();
    store.connections.lock().unwrap().insert(
        user.clone(),
        LibraryConnection::new(user.clone(), address, "me".into(), password),
    );

    let library = Arc::new(LibraryService::new(LibraryServiceDeps {
        connections: store.clone(),
        catalogue: music.clone(),
        tracks: store.clone(),
        cipher: Arc::new(FakeCipher),
        chart: Some(Arc::new(FakeChart)),
    }));
    let broadcaster = Broadcaster::new(BroadcasterDeps {
        library: library.clone(),
        stations: store.clone(),
        airings: store.clone(),
        plays: store.clone(),
        gains: store.clone(),
        audio: music.clone(),
        engine: engine.clone(),
        random: Arc::new(FixedRandom(0)),
        clock: clock.clone(),
        song_folder: folder.path().to_path_buf(),
    });
    let directory = Arc::new(StationDirectory {
        entries: music.clone(),
        stations: store.clone(),
        station_command: store.clone(),
        connections: store.clone(),
        library: library.clone(),
    });
    let service = StationService::new(StationServiceDeps {
        commands: store.clone(),
        queries: store.clone(),
        link_commands: store.clone(),
        link_queries: store.clone(),
        secrets: Arc::new(FakeLinkSecrets::default()),
        cipher: Arc::new(FakeCipher),
        random: Arc::new(FixedRandom(0)),
        library: library.clone(),
        broadcaster: broadcaster.clone(),
        directory: directory.clone(),
        public_url: "http://radio.test".into(),
    });
    let reporter = PlayReporter {
        queue: store.clone(),
        reports: music.clone(),
        library: library.clone(),
        clock,
    };
    World {
        user,
        store,
        music,
        engine,
        library,
        broadcaster,
        service,
        reporter,
        directory,
        folder,
    }
}

pub fn draft(rules: StationRules) -> StationDraft {
    StationDraft {
        name: StationName::new("90s").unwrap(),
        colour: StationColour::Red,
        rules,
    }
}

impl World {
    pub async fn station(&self) -> Station {
        self.service
            .create(&self.user, draft(StationRules::default()))
            .await
            .unwrap()
    }
}

pub async fn hear(listener: &mut Listener, duration: Duration) -> Vec<u8> {
    let deadline = Instant::now() + duration;
    let mut markers = Vec::new();
    while let Ok(Some(chunk)) = tokio::time::timeout_at(deadline, listener.next()).await {
        markers.push(chunk[0]);
    }
    markers
}
