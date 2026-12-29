use chrono::{DateTime, Utc};

use crate::errors::DomainError;
use crate::library::LibraryConnection;
use crate::track::{Gain, Track, TrackId};
use crate::user::UserId;

#[async_trait::async_trait]
pub trait LibraryConnectionCommandPort: Send + Sync {
    async fn save(&self, connection: &LibraryConnection) -> Result<(), DomainError>;
    async fn delete(&self, user_id: &UserId) -> Result<(), DomainError>;
}

#[async_trait::async_trait]
pub trait LibraryConnectionQueryPort: Send + Sync {
    async fn find(&self, user_id: &UserId) -> Result<Option<LibraryConnection>, DomainError>;
    async fn all(&self) -> Result<Vec<LibraryConnection>, DomainError>;
}

#[async_trait::async_trait]
pub trait TrackCachePort: Send + Sync {
    async fn replace(&self, user_id: &UserId, tracks: &[Track]) -> Result<(), DomainError>;
    async fn tracks(&self, user_id: &UserId) -> Result<Vec<Track>, DomainError>;
    async fn refreshed_at(&self, user_id: &UserId) -> Result<Option<DateTime<Utc>>, DomainError>;
}

#[async_trait::async_trait]
pub trait MeasuredGainPort: Send + Sync {
    async fn find(&self, user_id: &UserId, id: &TrackId) -> Result<Option<Gain>, DomainError>;
    async fn save(&self, user_id: &UserId, id: &TrackId, gain: Gain) -> Result<(), DomainError>;
}
