use std::collections::HashSet;

use domain::errors::DomainError;
use domain::library::{LibraryLogin, Playlist, PlaylistId};
use domain::ports::MusicCataloguePort;
use domain::track::{Track, TrackId};

use crate::client::SubsonicClient;

const PAGE_SIZE: usize = 500;

#[async_trait::async_trait]
impl MusicCataloguePort for SubsonicClient {
    async fn check(&self, login: &LibraryLogin) -> Result<(), DomainError> {
        self.call(login, "ping", &[]).await.map(|_| ())
    }

    async fn all_tracks(&self, login: &LibraryLogin) -> Result<Vec<Track>, DomainError> {
        let page_size = PAGE_SIZE.to_string();
        let mut tracks = Vec::new();

        loop {
            let offset = tracks.len().to_string();
            let parameters = [
                ("query", ""),
                ("songCount", page_size.as_str()),
                ("songOffset", offset.as_str()),
                ("artistCount", "0"),
                ("albumCount", "0"),
            ];
            let page = self
                .call(login, "search3", &parameters)
                .await?
                .search_result3
                .song;
            let is_last = page.len() < PAGE_SIZE;
            tracks.extend(page.into_iter().map(Track::from));

            if is_last {
                return Ok(tracks);
            }
        }
    }

    async fn playlists(&self, login: &LibraryLogin) -> Result<Vec<Playlist>, DomainError> {
        let payload = self.call(login, "getPlaylists", &[]).await?;
        Ok(payload
            .playlists
            .playlist
            .into_iter()
            .map(Playlist::from)
            .collect())
    }

    async fn playlist_tracks(
        &self,
        login: &LibraryLogin,
        id: &PlaylistId,
    ) -> Result<HashSet<TrackId>, DomainError> {
        let payload = self
            .call(login, "getPlaylist", &[("id", id.value())])
            .await?;
        Ok(payload
            .playlist
            .entry
            .into_iter()
            .map(|entry| TrackId::new(entry.id))
            .collect())
    }
}
