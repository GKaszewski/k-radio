use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Mutex;

use chrono::{DateTime, Utc};

use crate::errors::DomainError;
use crate::library::{LibraryLogin, Playlist, PlaylistId};
use crate::ports::{
    DirectoryEntryId, MusicCataloguePort, PlayReportPort, SongAudioPort, StationDirectoryPort,
};
use crate::track::{Track, TrackId};

#[derive(Default)]
pub struct FakeLibrary {
    pub tracks: Mutex<Vec<Track>>,
    pub playlists: Mutex<HashMap<PlaylistId, HashSet<TrackId>>>,
    pub plays: Mutex<Vec<(TrackId, DateTime<Utc>)>>,
    pub listed: Mutex<HashMap<String, (String, String)>>,
    pub fetched: Mutex<Vec<TrackId>>,
    pub broken_songs: Mutex<HashSet<TrackId>>,
    pub is_down: Mutex<bool>,
    pub refuses_directory: bool,
}

impl FakeLibrary {
    fn answer(&self) -> Result<(), DomainError> {
        match *self.is_down.lock().unwrap() {
            true => Err(DomainError::Unavailable("the library is down".into())),
            false => Ok(()),
        }
    }
}

#[async_trait::async_trait]
impl MusicCataloguePort for FakeLibrary {
    async fn check(&self, _: &LibraryLogin) -> Result<(), DomainError> {
        self.answer()
    }

    async fn all_tracks(&self, _: &LibraryLogin) -> Result<Vec<Track>, DomainError> {
        self.answer()?;
        Ok(self.tracks.lock().unwrap().clone())
    }

    async fn playlists(&self, _: &LibraryLogin) -> Result<Vec<Playlist>, DomainError> {
        self.answer()?;
        let playlists = self.playlists.lock().unwrap();
        Ok(playlists
            .keys()
            .map(|id| Playlist {
                id: id.clone(),
                name: id.value().to_string(),
            })
            .collect())
    }

    async fn playlist_tracks(
        &self,
        _: &LibraryLogin,
        id: &PlaylistId,
    ) -> Result<HashSet<TrackId>, DomainError> {
        self.answer()?;
        let playlists = self.playlists.lock().unwrap();
        playlists
            .get(id)
            .cloned()
            .ok_or_else(|| DomainError::Unavailable("playlist not found".into()))
    }
}

#[async_trait::async_trait]
impl SongAudioPort for FakeLibrary {
    async fn fetch(
        &self,
        _: &LibraryLogin,
        id: &TrackId,
        destination: &Path,
    ) -> Result<(), DomainError> {
        self.fetched.lock().unwrap().push(id.clone());
        self.answer()?;
        if self.broken_songs.lock().unwrap().contains(id) {
            return Err(DomainError::Unavailable("song not found".into()));
        }
        std::fs::write(destination, id.value())
            .map_err(|error| DomainError::Unavailable(error.to_string()))
    }
}

#[async_trait::async_trait]
impl PlayReportPort for FakeLibrary {
    async fn report(
        &self,
        _: &LibraryLogin,
        id: &TrackId,
        heard_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        self.answer()?;
        self.plays.lock().unwrap().push((id.clone(), heard_at));
        Ok(())
    }
}

#[async_trait::async_trait]
impl StationDirectoryPort for FakeLibrary {
    async fn may_edit(&self, _: &LibraryLogin) -> Result<bool, DomainError> {
        self.answer()?;
        Ok(!self.refuses_directory)
    }

    async fn add(
        &self,
        _: &LibraryLogin,
        name: &str,
        stream_url: &str,
    ) -> Result<DirectoryEntryId, DomainError> {
        self.answer()?;
        let mut listed = self.listed.lock().unwrap();
        let id = format!("entry{}", listed.len());
        listed.insert(id.clone(), (name.to_string(), stream_url.to_string()));
        Ok(DirectoryEntryId(id))
    }

    async fn update(
        &self,
        _: &LibraryLogin,
        id: &DirectoryEntryId,
        name: &str,
        stream_url: &str,
    ) -> Result<(), DomainError> {
        self.answer()?;
        let entry = (name.to_string(), stream_url.to_string());
        match self.listed.lock().unwrap().get_mut(&id.0) {
            Some(listed) => *listed = entry,
            None => return Err(DomainError::Unavailable("entry not found".into())),
        }
        Ok(())
    }

    async fn remove(&self, _: &LibraryLogin, id: &DirectoryEntryId) -> Result<(), DomainError> {
        self.answer()?;
        self.listed.lock().unwrap().remove(&id.0);
        Ok(())
    }
}
