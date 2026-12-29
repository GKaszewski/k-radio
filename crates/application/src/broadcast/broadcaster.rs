use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use chrono::TimeDelta;
use tokio::sync::Mutex;

use domain::errors::DomainError;
use domain::listening::{LinkKind, Play};
use domain::ports::{
    AiringLogPort, AudioEnginePort, ClockPort, MeasuredGainPort, PlayQueuePort, RandomPort,
    SongAudioPort, StationQueryPort,
};
use domain::station::{Station, StationId};
use domain::timeline::{Airing, Timeline};
use domain::track::Track;

use crate::library::LibraryService;

use super::channel::Channel;
use super::deck::{Interruption, is_same};
use super::live::{Listener, Live};
use super::loader::{LoadedSong, SongLoader};
use super::show::Show;

const REMEMBERED_DAYS: i64 = 8;
const HISTORY_SONGS: usize = 100;

pub struct BroadcasterDeps {
    pub library: Arc<LibraryService>,
    pub stations: Arc<dyn StationQueryPort>,
    pub airings: Arc<dyn AiringLogPort>,
    pub plays: Arc<dyn PlayQueuePort>,
    pub gains: Arc<dyn MeasuredGainPort>,
    pub audio: Arc<dyn SongAudioPort>,
    pub engine: Arc<dyn AudioEnginePort>,
    pub random: Arc<dyn RandomPort>,
    pub clock: Arc<dyn ClockPort>,
    pub song_folder: PathBuf,
}

pub struct Broadcaster {
    library: Arc<LibraryService>,
    stations: Arc<dyn StationQueryPort>,
    airings: Arc<dyn AiringLogPort>,
    plays: Arc<dyn PlayQueuePort>,
    random: Arc<dyn RandomPort>,
    clock: Arc<dyn ClockPort>,
    loader: SongLoader,
    channels: Mutex<HashMap<StationId, Arc<Channel>>>,
}

impl Broadcaster {
    pub fn new(deps: BroadcasterDeps) -> Arc<Self> {
        Arc::new(Self {
            loader: SongLoader {
                library: deps.library.clone(),
                audio: deps.audio,
                engine: deps.engine,
                gains: deps.gains,
                clock: deps.clock.clone(),
                song_folder: deps.song_folder,
            },
            library: deps.library,
            stations: deps.stations,
            airings: deps.airings,
            plays: deps.plays,
            random: deps.random,
            clock: deps.clock,
            channels: Mutex::default(),
        })
    }

    pub async fn on_air(&self, station: &Station) -> Result<Option<Airing>, DomainError> {
        let channel = self.channel(&station.id).await?;
        let mut schedule = channel.schedule.lock().await;
        let announced = schedule.live.as_ref().and_then(|live| live.on_air());
        match announced {
            Some(airing) => Ok(Some(airing)),
            None => {
                self.tune_in(station, &channel, &mut schedule.timeline)
                    .await
            }
        }
    }

    pub async fn recently_aired(&self, station: &Station) -> Result<Vec<Airing>, DomainError> {
        let now = self.clock.now();
        let earliest = now - TimeDelta::days(REMEMBERED_DAYS);
        let airings = self.airings.since(&station.id, earliest).await?;
        Ok(airings
            .into_iter()
            .rev()
            .filter(|airing| airing.starts_at <= now)
            .take(HISTORY_SONGS)
            .collect())
    }

    pub async fn join(
        self: &Arc<Self>,
        station: &Station,
        kind: LinkKind,
    ) -> Result<Option<Listener>, DomainError> {
        let channel = self.channel(&station.id).await?;
        let mut schedule = channel.schedule.lock().await;

        if let Some(live) = &schedule.live {
            return Ok(Some(live.listen(channel.clone(), kind, self.clock.clone())));
        }

        let Some(airing) = self
            .tune_in(station, &channel, &mut schedule.timeline)
            .await?
        else {
            return Ok(None);
        };
        let live = Arc::new(Live::new());
        let show = Show::open(self.clone(), channel.clone(), live.clone())?;
        live.announce(airing.clone());
        let listener = live.listen(channel.clone(), kind, self.clock.clone());
        schedule.live = Some(live.clone());
        tokio::spawn(run_show(show, airing, channel.clone(), live));
        Ok(Some(listener))
    }

    pub async fn is_live(&self, id: &StationId) -> bool {
        let channel = self.channels.lock().await.get(id).cloned();
        match channel {
            Some(channel) => channel.schedule.lock().await.live.is_some(),
            None => false,
        }
    }

    pub async fn rules_changed(&self, id: &StationId) {
        if let Some(channel) = self.channels.lock().await.get(id).cloned() {
            channel.schedule.lock().await.timeline.forget_plan();
            channel.rules_changed();
        }
    }

    pub async fn link_replaced(&self, id: &StationId, kind: LinkKind) {
        if let Some(channel) = self.channels.lock().await.get(id) {
            channel.disconnect(kind);
        }
    }

    pub async fn close(&self, id: &StationId) {
        if let Some(channel) = self.channels.lock().await.remove(id) {
            channel.disconnect(LinkKind::Private);
            channel.disconnect(LinkKind::Share);
        }
    }

    pub async fn close_all(&self) {
        let ids: Vec<StationId> = self.channels.lock().await.keys().cloned().collect();
        for id in ids {
            self.close(&id).await;
        }
    }

    pub(super) fn engine(&self) -> &dyn AudioEnginePort {
        self.loader.engine.as_ref()
    }

    pub(super) async fn load_in_progress(
        &self,
        channel: &Channel,
        airing: &Airing,
    ) -> Result<LoadedSong, DomainError> {
        let station = self.station(&channel.station_id).await?;
        self.loader.load_in_progress(&station.owner, airing).await
    }

    pub(super) async fn load_next(
        &self,
        channel: &Channel,
    ) -> Result<Option<LoadedSong>, DomainError> {
        let station = self.station(&channel.station_id).await?;
        let pool = self.library.pool(&station.owner, &station.rules).await?;
        let planned = channel.schedule.lock().await.timeline.upcoming(
            &pool,
            &station.rules.spacing,
            self.random.as_ref(),
        );
        let Some(track) = planned else {
            return Ok(None);
        };

        let loaded = self.loader.load_ahead(&station.owner, track).await;
        if loaded.is_err() {
            channel.schedule.lock().await.timeline.forget_plan();
        }
        loaded.map(Some)
    }

    pub(super) async fn begin(&self, channel: &Channel, track: Track) -> Airing {
        let now = self.clock.now();
        let airing = channel.schedule.lock().await.timeline.play(track, now);
        self.record(channel, &airing).await;
        airing
    }

    pub(super) async fn count_play(&self, channel: &Channel, track: &Track) {
        let heard_at = channel.meter().take_play(track.duration, self.clock.now());
        let Some(heard_at) = heard_at else {
            return;
        };
        if let Err(error) = self.queue_play(channel, track, heard_at).await {
            tracing::error!(track = track.id.value(), %error, "a play was lost");
        }
    }

    async fn queue_play(
        &self,
        channel: &Channel,
        track: &Track,
        heard_at: chrono::DateTime<chrono::Utc>,
    ) -> Result<(), DomainError> {
        let station = self.station(&channel.station_id).await?;
        if !self.library.counts_plays(&station.owner).await? {
            return Ok(());
        }
        let play = Play::new(station.owner, track.id.clone(), heard_at);
        self.plays.add(&play).await
    }

    async fn tune_in(
        &self,
        station: &Station,
        channel: &Channel,
        timeline: &mut Timeline,
    ) -> Result<Option<Airing>, DomainError> {
        let now = self.clock.now();
        if let Some(current) = timeline.current().filter(|current| current.covers(now)) {
            return Ok(Some(current.clone()));
        }

        let pool = self.library.pool(&station.owner, &station.rules).await?;
        let airing = timeline.tune_in(now, &pool, &station.rules.spacing, self.random.as_ref());
        if let Some(airing) = &airing {
            self.record(channel, airing).await;
        }
        Ok(airing)
    }

    async fn record(&self, channel: &Channel, airing: &Airing) {
        channel.meter().song_changed(self.clock.now());
        if let Err(error) = self.airings.append(&channel.station_id, airing).await {
            tracing::warn!(station = %channel.station_id, %error, "an airing was not remembered");
        }
    }

    async fn station(&self, id: &StationId) -> Result<Station, DomainError> {
        self.stations
            .find(id)
            .await?
            .ok_or_else(|| DomainError::NotFound("station not found".into()))
    }

    async fn channel(&self, id: &StationId) -> Result<Arc<Channel>, DomainError> {
        let mut channels = self.channels.lock().await;
        if let Some(channel) = channels.get(id) {
            return Ok(channel.clone());
        }
        let earliest = self.clock.now() - TimeDelta::days(REMEMBERED_DAYS);
        let history = self.airings.since(id, earliest).await?;
        let channel = Arc::new(Channel::new(id.clone(), Timeline::resume(history)));
        channels.insert(id.clone(), channel.clone());
        Ok(channel)
    }
}

async fn run_show(show: Show, airing: Airing, channel: Arc<Channel>, live: Arc<Live>) {
    tracing::info!(station = %channel.station_id, "broadcast started");
    match show.run(airing).await {
        Ok(()) => tracing::info!(station = %channel.station_id, "nothing left to play"),
        Err(Interruption::Abandoned) => {
            tracing::info!(station = %channel.station_id, "broadcast stopped, nobody is listening");
        }
        Err(Interruption::EncoderFailed(error)) => {
            tracing::error!(station = %channel.station_id, %error, "broadcast failed");
        }
    }
    let mut schedule = channel.schedule.lock().await;
    if is_same(&schedule.live, &live) {
        schedule.live = None;
    }
}
