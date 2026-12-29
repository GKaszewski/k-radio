use std::collections::HashSet;

use domain::errors::DomainError;
use domain::library::LibraryLogin;
use domain::ports::FavouritesPort;
use domain::track::TrackId;

use crate::client::SubsonicClient;

#[async_trait::async_trait]
impl FavouritesPort for SubsonicClient {
    async fn favourites(&self, login: &LibraryLogin) -> Result<HashSet<TrackId>, DomainError> {
        let payload = self.call(login, "getStarred2", &[]).await?;
        Ok(payload
            .starred2
            .song
            .into_iter()
            .map(|song| TrackId::new(song.id))
            .collect())
    }

    async fn mark(
        &self,
        login: &LibraryLogin,
        id: &TrackId,
        is_favourite: bool,
    ) -> Result<(), DomainError> {
        let endpoint = if is_favourite { "star" } else { "unstar" };
        self.call(login, endpoint, &[("id", id.value())])
            .await
            .map(|_| ())
    }
}
