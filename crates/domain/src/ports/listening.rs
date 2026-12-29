use chrono::{DateTime, Utc};

use crate::errors::DomainError;
use crate::listening::{LinkDigest, LinkKind, ListeningLink, Play, PlayId};
use crate::station::StationId;
use crate::timeline::Airing;

pub trait LinkSecretPort: Send + Sync {
    fn generate(&self) -> String;
    fn digest(&self, secret: &str) -> LinkDigest;
}

#[async_trait::async_trait]
pub trait ListeningLinkCommandPort: Send + Sync {
    async fn save(&self, link: &ListeningLink) -> Result<(), DomainError>;
}

#[async_trait::async_trait]
pub trait ListeningLinkQueryPort: Send + Sync {
    async fn find_by_digest(
        &self,
        digest: &LinkDigest,
    ) -> Result<Option<ListeningLink>, DomainError>;
    async fn find(
        &self,
        station_id: &StationId,
        kind: LinkKind,
    ) -> Result<Option<ListeningLink>, DomainError>;
}

#[async_trait::async_trait]
pub trait AiringLogPort: Send + Sync {
    async fn append(&self, station_id: &StationId, airing: &Airing) -> Result<(), DomainError>;
    async fn since(
        &self,
        station_id: &StationId,
        earliest: DateTime<Utc>,
    ) -> Result<Vec<Airing>, DomainError>;
    async fn delete_before(&self, earliest: DateTime<Utc>) -> Result<(), DomainError>;
}

#[async_trait::async_trait]
pub trait PlayQueuePort: Send + Sync {
    async fn add(&self, play: &Play) -> Result<(), DomainError>;
    async fn due(&self, now: DateTime<Utc>) -> Result<Vec<Play>, DomainError>;
    async fn postpone(&self, id: &PlayId, until: DateTime<Utc>) -> Result<(), DomainError>;
    async fn remove(&self, id: &PlayId) -> Result<(), DomainError>;
}
