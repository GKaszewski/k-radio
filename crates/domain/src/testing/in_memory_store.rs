use std::collections::HashMap;
use std::sync::Mutex;

use chrono::{DateTime, Utc};

use crate::errors::DomainError;
use crate::library::LibraryConnection;
use crate::listening::{LinkDigest, LinkKind, ListeningLink, Play, PlayId, StationListLink};
use crate::ports::{
    AiringLogPort, DirectoryEntryId, LibraryConnectionCommandPort, LibraryConnectionQueryPort,
    ListeningLinkCommandPort, ListeningLinkQueryPort, MeasuredGainPort, PlayQueuePort,
    StationCommandPort, StationListLinkPort, StationQueryPort, TrackCachePort, UserCommandPort,
    UserQueryPort,
};
use crate::station::{Station, StationId};
use crate::timeline::Airing;
use crate::track::{Gain, Track, TrackId};
use crate::user::{Email, User, UserId, Username};

type CachedTracks = (DateTime<Utc>, Vec<Track>);

#[derive(Default)]
pub struct InMemoryStore {
    pub users: Mutex<Vec<User>>,
    pub connections: Mutex<HashMap<UserId, LibraryConnection>>,
    pub tracks: Mutex<HashMap<UserId, CachedTracks>>,
    pub gains: Mutex<HashMap<(UserId, TrackId), Gain>>,
    pub stations: Mutex<Vec<Station>>,
    pub directory: Mutex<HashMap<StationId, DirectoryEntryId>>,
    pub links: Mutex<HashMap<(StationId, LinkKind), ListeningLink>>,
    pub list_links: Mutex<HashMap<UserId, StationListLink>>,
    pub airings: Mutex<Vec<(StationId, Airing)>>,
    pub plays: Mutex<Vec<(DateTime<Utc>, Play)>>,
}

#[async_trait::async_trait]
impl UserCommandPort for InMemoryStore {
    async fn save(&self, user: &User) -> Result<(), DomainError> {
        let mut users = self.users.lock().unwrap();
        users.retain(|known| known.id() != user.id());
        users.push(user.clone());
        Ok(())
    }

    async fn save_first(&self, user: &User) -> Result<(), DomainError> {
        let mut users = self.users.lock().unwrap();
        if !users.is_empty() {
            return Err(DomainError::Forbidden("an account already exists".into()));
        }
        users.push(user.clone());
        Ok(())
    }
}

#[async_trait::async_trait]
impl UserQueryPort for InMemoryStore {
    async fn any_exist(&self) -> Result<bool, DomainError> {
        Ok(!self.users.lock().unwrap().is_empty())
    }

    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, DomainError> {
        let users = self.users.lock().unwrap();
        Ok(users.iter().find(|user| user.id() == id).cloned())
    }

    async fn find_by_username(&self, username: &Username) -> Result<Option<User>, DomainError> {
        let users = self.users.lock().unwrap();
        Ok(users
            .iter()
            .find(|user| user.username() == username)
            .cloned())
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, DomainError> {
        let users = self.users.lock().unwrap();
        Ok(users.iter().find(|user| user.email() == email).cloned())
    }
}

#[async_trait::async_trait]
impl LibraryConnectionCommandPort for InMemoryStore {
    async fn save(&self, connection: &LibraryConnection) -> Result<(), DomainError> {
        let mut connections = self.connections.lock().unwrap();
        connections.insert(connection.user_id.clone(), connection.clone());
        Ok(())
    }

    async fn delete(&self, user_id: &UserId) -> Result<(), DomainError> {
        self.connections.lock().unwrap().remove(user_id);
        self.tracks.lock().unwrap().remove(user_id);
        Ok(())
    }
}

#[async_trait::async_trait]
impl LibraryConnectionQueryPort for InMemoryStore {
    async fn find(&self, user_id: &UserId) -> Result<Option<LibraryConnection>, DomainError> {
        Ok(self.connections.lock().unwrap().get(user_id).cloned())
    }

    async fn all(&self) -> Result<Vec<LibraryConnection>, DomainError> {
        Ok(self.connections.lock().unwrap().values().cloned().collect())
    }
}

#[async_trait::async_trait]
impl TrackCachePort for InMemoryStore {
    async fn replace(&self, user_id: &UserId, tracks: &[Track]) -> Result<(), DomainError> {
        let entry = (Utc::now(), tracks.to_vec());
        self.tracks.lock().unwrap().insert(user_id.clone(), entry);
        Ok(())
    }

    async fn tracks(&self, user_id: &UserId) -> Result<Vec<Track>, DomainError> {
        let tracks = self.tracks.lock().unwrap();
        Ok(tracks
            .get(user_id)
            .map(|(_, tracks)| tracks.clone())
            .unwrap_or_default())
    }

    async fn refreshed_at(&self, user_id: &UserId) -> Result<Option<DateTime<Utc>>, DomainError> {
        Ok(self.tracks.lock().unwrap().get(user_id).map(|(at, _)| *at))
    }
}

#[async_trait::async_trait]
impl MeasuredGainPort for InMemoryStore {
    async fn find(&self, user_id: &UserId, id: &TrackId) -> Result<Option<Gain>, DomainError> {
        let key = (user_id.clone(), id.clone());
        Ok(self.gains.lock().unwrap().get(&key).copied())
    }

    async fn save(&self, user_id: &UserId, id: &TrackId, gain: Gain) -> Result<(), DomainError> {
        let key = (user_id.clone(), id.clone());
        self.gains.lock().unwrap().insert(key, gain);
        Ok(())
    }
}

#[async_trait::async_trait]
impl StationCommandPort for InMemoryStore {
    async fn save(&self, station: &Station) -> Result<(), DomainError> {
        let mut stations = self.stations.lock().unwrap();
        stations.retain(|known| known.id != station.id);
        stations.push(station.clone());
        Ok(())
    }

    async fn delete(&self, id: &StationId) -> Result<(), DomainError> {
        self.stations
            .lock()
            .unwrap()
            .retain(|station| station.id != *id);
        self.links
            .lock()
            .unwrap()
            .retain(|(station, _), _| station != id);
        self.directory.lock().unwrap().remove(id);
        self.airings
            .lock()
            .unwrap()
            .retain(|(station, _)| station != id);
        Ok(())
    }

    async fn remember_directory_entry(
        &self,
        id: &StationId,
        entry: Option<&DirectoryEntryId>,
    ) -> Result<(), DomainError> {
        let mut directory = self.directory.lock().unwrap();
        match entry {
            Some(entry) => directory.insert(id.clone(), entry.clone()),
            None => directory.remove(id),
        };
        Ok(())
    }
}

#[async_trait::async_trait]
impl StationQueryPort for InMemoryStore {
    async fn find(&self, id: &StationId) -> Result<Option<Station>, DomainError> {
        let stations = self.stations.lock().unwrap();
        Ok(stations.iter().find(|station| station.id == *id).cloned())
    }

    async fn owned_by(&self, user_id: &UserId) -> Result<Vec<Station>, DomainError> {
        let stations = self.stations.lock().unwrap();
        Ok(stations
            .iter()
            .filter(|station| station.owner == *user_id)
            .cloned()
            .collect())
    }

    async fn directory_entry(
        &self,
        id: &StationId,
    ) -> Result<Option<DirectoryEntryId>, DomainError> {
        Ok(self.directory.lock().unwrap().get(id).cloned())
    }
}

#[async_trait::async_trait]
impl ListeningLinkCommandPort for InMemoryStore {
    async fn save(&self, link: &ListeningLink) -> Result<(), DomainError> {
        let key = (link.station_id.clone(), link.kind);
        self.links.lock().unwrap().insert(key, link.clone());
        Ok(())
    }
}

#[async_trait::async_trait]
impl ListeningLinkQueryPort for InMemoryStore {
    async fn find_by_digest(
        &self,
        digest: &LinkDigest,
    ) -> Result<Option<ListeningLink>, DomainError> {
        let links = self.links.lock().unwrap();
        Ok(links.values().find(|link| link.digest == *digest).cloned())
    }

    async fn find(
        &self,
        station_id: &StationId,
        kind: LinkKind,
    ) -> Result<Option<ListeningLink>, DomainError> {
        let key = (station_id.clone(), kind);
        Ok(self.links.lock().unwrap().get(&key).cloned())
    }
}

#[async_trait::async_trait]
impl StationListLinkPort for InMemoryStore {
    async fn save(&self, link: &StationListLink) -> Result<(), DomainError> {
        let mut links = self.list_links.lock().unwrap();
        links.insert(link.owner.clone(), link.clone());
        Ok(())
    }

    async fn find_by_digest(
        &self,
        digest: &LinkDigest,
    ) -> Result<Option<StationListLink>, DomainError> {
        let links = self.list_links.lock().unwrap();
        Ok(links.values().find(|link| link.digest == *digest).cloned())
    }

    async fn find(&self, owner: &UserId) -> Result<Option<StationListLink>, DomainError> {
        Ok(self.list_links.lock().unwrap().get(owner).cloned())
    }
}

#[async_trait::async_trait]
impl AiringLogPort for InMemoryStore {
    async fn append(&self, station_id: &StationId, airing: &Airing) -> Result<(), DomainError> {
        let entry = (station_id.clone(), airing.clone());
        self.airings.lock().unwrap().push(entry);
        Ok(())
    }

    async fn since(
        &self,
        station_id: &StationId,
        earliest: DateTime<Utc>,
    ) -> Result<Vec<Airing>, DomainError> {
        let airings = self.airings.lock().unwrap();
        Ok(airings
            .iter()
            .filter(|(station, airing)| station == station_id && airing.starts_at >= earliest)
            .map(|(_, airing)| airing.clone())
            .collect())
    }

    async fn delete_before(&self, earliest: DateTime<Utc>) -> Result<(), DomainError> {
        let mut airings = self.airings.lock().unwrap();
        airings.retain(|(_, airing)| airing.starts_at >= earliest);
        Ok(())
    }
}

#[async_trait::async_trait]
impl PlayQueuePort for InMemoryStore {
    async fn add(&self, play: &Play) -> Result<(), DomainError> {
        self.plays
            .lock()
            .unwrap()
            .push((play.heard_at, play.clone()));
        Ok(())
    }

    async fn due(&self, now: DateTime<Utc>) -> Result<Vec<Play>, DomainError> {
        let plays = self.plays.lock().unwrap();
        Ok(plays
            .iter()
            .filter(|(due_at, _)| *due_at <= now)
            .map(|(_, play)| play.clone())
            .collect())
    }

    async fn postpone(&self, id: &PlayId, until: DateTime<Utc>) -> Result<(), DomainError> {
        let mut plays = self.plays.lock().unwrap();
        for (due_at, play) in plays.iter_mut().filter(|(_, play)| play.id == *id) {
            *due_at = until;
            play.attempts += 1;
        }
        Ok(())
    }

    async fn remove(&self, id: &PlayId) -> Result<(), DomainError> {
        self.plays
            .lock()
            .unwrap()
            .retain(|(_, play)| play.id != *id);
        Ok(())
    }
}
