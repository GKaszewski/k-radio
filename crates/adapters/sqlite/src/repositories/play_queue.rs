use chrono::{DateTime, Utc};
use sqlx::SqlitePool;

use domain::errors::DomainError;
use domain::listening::{Play, PlayId};
use domain::ports::PlayQueuePort;
use domain::track::TrackId;
use domain::user::UserId;

use super::shared::{db_err, instant, parsed};

pub struct SqlitePlayQueue {
    pool: SqlitePool,
}

impl SqlitePlayQueue {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct PlayRow {
    id: String,
    user_id: String,
    track_id: String,
    heard_at: i64,
    attempts: u32,
}

impl PlayRow {
    fn into_domain(self) -> Result<Play, DomainError> {
        Ok(Play {
            id: PlayId::from_uuid(parsed(&self.id)?),
            user_id: UserId::from_uuid(parsed(&self.user_id)?),
            track_id: TrackId::new(self.track_id),
            heard_at: instant(self.heard_at)?,
            attempts: self.attempts,
        })
    }
}

#[async_trait::async_trait]
impl PlayQueuePort for SqlitePlayQueue {
    async fn add(&self, play: &Play) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO unsent_plays (id, user_id, track_id, heard_at, due_at)
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(play.id.to_string())
        .bind(play.user_id.to_string())
        .bind(play.track_id.value())
        .bind(play.heard_at.timestamp_millis())
        .bind(play.heard_at.timestamp_millis())
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }

    async fn due(&self, now: DateTime<Utc>) -> Result<Vec<Play>, DomainError> {
        sqlx::query_as::<_, PlayRow>(
            "SELECT * FROM unsent_plays WHERE due_at <= ? ORDER BY heard_at",
        )
        .bind(now.timestamp_millis())
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?
        .into_iter()
        .map(PlayRow::into_domain)
        .collect()
    }

    async fn postpone(&self, id: &PlayId, until: DateTime<Utc>) -> Result<(), DomainError> {
        sqlx::query("UPDATE unsent_plays SET due_at = ?, attempts = attempts + 1 WHERE id = ?")
            .bind(until.timestamp_millis())
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn remove(&self, id: &PlayId) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM unsent_plays WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}
