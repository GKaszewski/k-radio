use chrono::{DateTime, Utc};
use sqlx::SqlitePool;

use domain::errors::DomainError;
use domain::ports::AiringLogPort;
use domain::station::StationId;
use domain::timeline::Airing;

use super::shared::{db_err, from_json, instant, to_json};
use super::stored_track::StoredTrack;

pub struct SqliteAiringLog {
    pool: SqlitePool,
}

impl SqliteAiringLog {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl AiringLogPort for SqliteAiringLog {
    async fn append(&self, station_id: &StationId, airing: &Airing) -> Result<(), DomainError> {
        sqlx::query("INSERT INTO airings (station_id, starts_at, track) VALUES (?, ?, ?)")
            .bind(station_id.to_string())
            .bind(airing.starts_at.timestamp_millis())
            .bind(to_json(&StoredTrack::from(&airing.track))?)
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn since(
        &self,
        station_id: &StationId,
        earliest: DateTime<Utc>,
    ) -> Result<Vec<Airing>, DomainError> {
        let rows: Vec<(i64, String)> = sqlx::query_as(
            "SELECT starts_at, track FROM airings
             WHERE station_id = ? AND starts_at >= ? ORDER BY starts_at",
        )
        .bind(station_id.to_string())
        .bind(earliest.timestamp_millis())
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?;
        rows.into_iter()
            .map(|(starts_at, track)| {
                Ok(Airing {
                    track: from_json::<StoredTrack>(&track)?.into(),
                    starts_at: instant(starts_at)?,
                })
            })
            .collect()
    }

    async fn delete_before(&self, earliest: DateTime<Utc>) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM airings WHERE starts_at < ?")
            .bind(earliest.timestamp_millis())
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}
