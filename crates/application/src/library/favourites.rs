use std::collections::HashSet;
use std::sync::Arc;

use domain::errors::DomainError;
use domain::ports::FavouritesPort;
use domain::track::TrackId;
use domain::user::UserId;

use super::LibraryService;

pub struct Favourites {
    pub source: Arc<dyn FavouritesPort>,
    pub library: Arc<LibraryService>,
}

impl Favourites {
    pub async fn all(&self, user_id: &UserId) -> Result<HashSet<TrackId>, DomainError> {
        let login = self.library.login(user_id).await?;
        self.source.favourites(&login).await
    }

    pub async fn mark(
        &self,
        user_id: &UserId,
        id: &TrackId,
        is_favourite: bool,
    ) -> Result<(), DomainError> {
        let login = self.library.login(user_id).await?;
        self.source.mark(&login, id, is_favourite).await
    }
}
