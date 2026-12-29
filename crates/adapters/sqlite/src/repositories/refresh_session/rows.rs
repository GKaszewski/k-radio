use domain::auth::{RefreshSession, RefreshSessionId};
use domain::errors::DomainError;
use domain::user::UserId;

use super::super::shared::parsed;

#[derive(sqlx::FromRow)]
pub struct RefreshSessionRow {
    pub id: String,
    pub user_id: String,
    pub token: String,
    pub expires_at: String,
    pub created_at: String,
}

impl RefreshSessionRow {
    pub fn into_domain(self) -> Result<RefreshSession, DomainError> {
        Ok(RefreshSession::from_persistence(
            RefreshSessionId::from_uuid(parsed(&self.id)?),
            UserId::from_uuid(parsed(&self.user_id)?),
            self.token,
            parsed(&self.expires_at)?,
            parsed(&self.created_at)?,
        ))
    }
}
