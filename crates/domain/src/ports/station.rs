use crate::errors::DomainError;
use crate::ports::DirectoryEntryId;
use crate::station::{Station, StationId};
use crate::user::UserId;

#[async_trait::async_trait]
pub trait StationCommandPort: Send + Sync {
    async fn save(&self, station: &Station) -> Result<(), DomainError>;
    async fn delete(&self, id: &StationId) -> Result<(), DomainError>;
    async fn remember_directory_entry(
        &self,
        id: &StationId,
        entry: Option<&DirectoryEntryId>,
    ) -> Result<(), DomainError>;
}

#[async_trait::async_trait]
pub trait StationQueryPort: Send + Sync {
    async fn find(&self, id: &StationId) -> Result<Option<Station>, DomainError>;
    async fn owned_by(&self, user_id: &UserId) -> Result<Vec<Station>, DomainError>;
    async fn directory_entry(
        &self,
        id: &StationId,
    ) -> Result<Option<DirectoryEntryId>, DomainError>;
}
