use std::collections::HashSet;
use std::path::Path;

use chrono::{DateTime, Utc};

use crate::errors::DomainError;
use crate::library::{LibraryLogin, Playlist, PlaylistId};
use crate::track::{Track, TrackId};

#[async_trait::async_trait]
pub trait MusicCataloguePort: Send + Sync {
    async fn check(&self, login: &LibraryLogin) -> Result<(), DomainError>;
    async fn all_tracks(&self, login: &LibraryLogin) -> Result<Vec<Track>, DomainError>;
    async fn playlists(&self, login: &LibraryLogin) -> Result<Vec<Playlist>, DomainError>;
    async fn playlist_tracks(
        &self,
        login: &LibraryLogin,
        id: &PlaylistId,
    ) -> Result<HashSet<TrackId>, DomainError>;
}

#[async_trait::async_trait]
pub trait SongAudioPort: Send + Sync {
    async fn fetch(
        &self,
        login: &LibraryLogin,
        id: &TrackId,
        destination: &Path,
    ) -> Result<(), DomainError>;
}

#[async_trait::async_trait]
pub trait PlayReportPort: Send + Sync {
    async fn report(
        &self,
        login: &LibraryLogin,
        id: &TrackId,
        heard_at: DateTime<Utc>,
    ) -> Result<(), DomainError>;
}

#[async_trait::async_trait]
pub trait FavouritesPort: Send + Sync {
    async fn favourites(&self, login: &LibraryLogin) -> Result<HashSet<TrackId>, DomainError>;
    async fn mark(
        &self,
        login: &LibraryLogin,
        id: &TrackId,
        is_favourite: bool,
    ) -> Result<(), DomainError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryEntryId(pub String);

#[async_trait::async_trait]
pub trait StationDirectoryPort: Send + Sync {
    async fn may_edit(&self, login: &LibraryLogin) -> Result<bool, DomainError>;
    async fn add(
        &self,
        login: &LibraryLogin,
        name: &str,
        stream_url: &str,
    ) -> Result<DirectoryEntryId, DomainError>;
    async fn update(
        &self,
        login: &LibraryLogin,
        id: &DirectoryEntryId,
        name: &str,
        stream_url: &str,
    ) -> Result<(), DomainError>;
    async fn remove(&self, login: &LibraryLogin, id: &DirectoryEntryId) -> Result<(), DomainError>;
}
