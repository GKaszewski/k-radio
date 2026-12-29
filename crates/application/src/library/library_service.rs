use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Mutex;
use tokio::time::Instant;

use domain::chart::ChartIndex;
use domain::errors::DomainError;
use domain::library::{CredentialCipher, LibraryConnection, LibraryLogin};
use domain::ports::{ChartPort, LibraryConnectionQueryPort, MusicCataloguePort, TrackCachePort};
use domain::station::StationRules;
use domain::timeline::{Pool, PoolContext};
use domain::track::{Track, TrackId};
use domain::user::UserId;

use super::playlist_cache::PlaylistCache;

const CHART_FRESH_FOR: Duration = Duration::from_secs(24 * 60 * 60);

pub struct LibraryServiceDeps {
    pub connections: Arc<dyn LibraryConnectionQueryPort>,
    pub catalogue: Arc<dyn MusicCataloguePort>,
    pub tracks: Arc<dyn TrackCachePort>,
    pub cipher: Arc<dyn CredentialCipher>,
    pub chart: Option<Arc<dyn ChartPort>>,
}

pub struct LibraryService {
    connections: Arc<dyn LibraryConnectionQueryPort>,
    catalogue: Arc<dyn MusicCataloguePort>,
    tracks: Arc<dyn TrackCachePort>,
    cipher: Arc<dyn CredentialCipher>,
    chart: Option<Arc<dyn ChartPort>>,
    playlists: PlaylistCache,
    chart_index: Mutex<Option<(Instant, Arc<ChartIndex>)>>,
}

impl LibraryService {
    pub fn new(deps: LibraryServiceDeps) -> Self {
        Self {
            playlists: PlaylistCache::new(deps.catalogue.clone()),
            connections: deps.connections,
            catalogue: deps.catalogue,
            tracks: deps.tracks,
            cipher: deps.cipher,
            chart: deps.chart,
            chart_index: Mutex::default(),
        }
    }

    pub fn has_charts(&self) -> bool {
        self.chart.is_some()
    }

    pub async fn connection(&self, user_id: &UserId) -> Result<LibraryConnection, DomainError> {
        self.connections
            .find(user_id)
            .await?
            .ok_or_else(|| DomainError::NotFound("no music library is connected".into()))
    }

    pub async fn counts_plays(&self, user_id: &UserId) -> Result<bool, DomainError> {
        Ok(self.connection(user_id).await?.counts_plays)
    }

    pub async fn login(&self, user_id: &UserId) -> Result<LibraryLogin, DomainError> {
        let connection = self.connection(user_id).await?;
        let password = String::from_utf8(self.cipher.decrypt(&connection.password)?)
            .map_err(|_| DomainError::InvalidInput("the stored password is damaged".into()))?;
        Ok(LibraryLogin {
            address: connection.address,
            username: connection.username,
            password,
        })
    }

    pub async fn refresh(&self, user_id: &UserId) -> Result<usize, DomainError> {
        let login = self.login(user_id).await?;
        let tracks = self.catalogue.all_tracks(&login).await?;
        self.tracks.replace(user_id, &tracks).await?;
        self.playlists.forget(user_id).await;
        Ok(tracks.len())
    }

    pub async fn pool(&self, user_id: &UserId, rules: &StationRules) -> Result<Pool, DomainError> {
        let tracks = self.tracks.tracks(user_id).await?;
        let context = PoolContext {
            playlists: self.playlists(user_id, rules).await?,
            chart_peaks: self.chart_peaks(rules, &tracks).await?,
        };
        Ok(Pool::select(rules, &tracks, &context))
    }

    async fn playlists(
        &self,
        user_id: &UserId,
        rules: &StationRules,
    ) -> Result<HashMap<domain::library::PlaylistId, std::collections::HashSet<TrackId>>, DomainError>
    {
        let wanted = rules.playlists();
        let mut playlists = HashMap::new();
        if wanted.is_empty() {
            return Ok(playlists);
        }
        let login = self.login(user_id).await?;
        for id in wanted {
            let songs = self.playlists.songs(user_id, &login, &id).await?;
            playlists.insert(id, songs);
        }
        Ok(playlists)
    }

    async fn chart_peaks(
        &self,
        rules: &StationRules,
        tracks: &[Track],
    ) -> Result<HashMap<TrackId, u8>, DomainError> {
        let Some(chart) = rules.chart else {
            return Ok(HashMap::new());
        };
        let index = self.chart_index().await?;
        Ok(tracks
            .iter()
            .filter_map(|track| {
                Some((
                    track.id.clone(),
                    index.best_position(track, chart.period())?,
                ))
            })
            .collect())
    }

    async fn chart_index(&self) -> Result<Arc<ChartIndex>, DomainError> {
        let chart = self.chart.as_ref().ok_or_else(|| {
            DomainError::InvalidInput("charts are switched off on this server".into())
        })?;
        let mut known = self.chart_index.lock().await;
        if let Some((read_at, index)) = known.as_ref()
            && read_at.elapsed() < CHART_FRESH_FOR
        {
            return Ok(index.clone());
        }

        let index = Arc::new(ChartIndex::new(chart.entries().await?));
        *known = Some((Instant::now(), index.clone()));
        Ok(index)
    }
}
