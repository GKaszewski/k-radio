use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Mutex;
use tokio::time::Instant;

use domain::errors::DomainError;
use domain::library::{LibraryLogin, PlaylistId};
use domain::ports::MusicCataloguePort;
use domain::track::TrackId;
use domain::user::UserId;

const FRESH_FOR: Duration = Duration::from_secs(15 * 60);

type Songs = HashSet<TrackId>;

pub struct PlaylistCache {
    catalogue: Arc<dyn MusicCataloguePort>,
    known: Mutex<HashMap<(UserId, PlaylistId), (Instant, Songs)>>,
}

impl PlaylistCache {
    pub fn new(catalogue: Arc<dyn MusicCataloguePort>) -> Self {
        Self {
            catalogue,
            known: Mutex::default(),
        }
    }

    pub async fn songs(
        &self,
        user_id: &UserId,
        login: &LibraryLogin,
        id: &PlaylistId,
    ) -> Result<Songs, DomainError> {
        let key = (user_id.clone(), id.clone());
        let known = self.known.lock().await.get(&key).cloned();
        if let Some((read_at, songs)) = &known
            && read_at.elapsed() < FRESH_FOR
        {
            return Ok(songs.clone());
        }

        match (self.catalogue.playlist_tracks(login, id).await, known) {
            (Ok(songs), _) => {
                let entry = (Instant::now(), songs.clone());
                self.known.lock().await.insert(key, entry);
                Ok(songs)
            }
            (Err(error), Some((_, songs))) => {
                tracing::warn!(playlist = id.value(), %error, "using an older copy of a playlist");
                Ok(songs)
            }
            (Err(error), None) => Err(error),
        }
    }

    pub async fn forget(&self, user_id: &UserId) {
        self.known
            .lock()
            .await
            .retain(|(owner, _), _| owner != user_id);
    }
}
