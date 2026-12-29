use chrono::{DateTime, Utc};
use sqlx::SqlitePool;

use domain::errors::DomainError;
use domain::library::{EncryptedCredential, LibraryAddress, LibraryConnection};
use domain::ports::{
    LibraryConnectionCommandPort, LibraryConnectionQueryPort, MeasuredGainPort, TrackCachePort,
};
use domain::track::{Gain, Track, TrackId};
use domain::user::UserId;

use super::shared::{db_err, from_json, instant, parsed, to_json};
use super::stored_track::StoredTrack;

pub struct SqliteLibraryRepository {
    pool: SqlitePool,
}

impl SqliteLibraryRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct ConnectionRow {
    user_id: String,
    address: String,
    username: String,
    password: Vec<u8>,
    counts_plays: bool,
    publishes_stations: bool,
}

impl ConnectionRow {
    fn into_domain(self) -> Result<LibraryConnection, DomainError> {
        Ok(LibraryConnection {
            user_id: UserId::from_uuid(parsed(&self.user_id)?),
            address: LibraryAddress::new(self.address)?,
            username: self.username,
            password: EncryptedCredential::from_persistence(self.password),
            counts_plays: self.counts_plays,
            publishes_stations: self.publishes_stations,
        })
    }
}

#[async_trait::async_trait]
impl LibraryConnectionCommandPort for SqliteLibraryRepository {
    async fn save(&self, connection: &LibraryConnection) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO library_connections
                (user_id, address, username, password, counts_plays, publishes_stations)
             VALUES (?, ?, ?, ?, ?, ?)
             ON CONFLICT(user_id) DO UPDATE SET
                address = excluded.address, username = excluded.username,
                password = excluded.password, counts_plays = excluded.counts_plays,
                publishes_stations = excluded.publishes_stations",
        )
        .bind(connection.user_id.to_string())
        .bind(connection.address.value())
        .bind(&connection.username)
        .bind(connection.password.value())
        .bind(connection.counts_plays)
        .bind(connection.publishes_stations)
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }

    async fn delete(&self, user_id: &UserId) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM library_connections WHERE user_id = ?")
            .bind(user_id.to_string())
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl LibraryConnectionQueryPort for SqliteLibraryRepository {
    async fn find(&self, user_id: &UserId) -> Result<Option<LibraryConnection>, DomainError> {
        sqlx::query_as::<_, ConnectionRow>("SELECT * FROM library_connections WHERE user_id = ?")
            .bind(user_id.to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(db_err)?
            .map(ConnectionRow::into_domain)
            .transpose()
    }

    async fn all(&self) -> Result<Vec<LibraryConnection>, DomainError> {
        sqlx::query_as::<_, ConnectionRow>("SELECT * FROM library_connections")
            .fetch_all(&self.pool)
            .await
            .map_err(db_err)?
            .into_iter()
            .map(ConnectionRow::into_domain)
            .collect()
    }
}

#[async_trait::async_trait]
impl TrackCachePort for SqliteLibraryRepository {
    async fn replace(&self, user_id: &UserId, tracks: &[Track]) -> Result<(), DomainError> {
        let user_id = user_id.to_string();
        let mut transaction = self.pool.begin().await.map_err(db_err)?;
        sqlx::query("DELETE FROM tracks WHERE user_id = ?")
            .bind(&user_id)
            .execute(&mut *transaction)
            .await
            .map_err(db_err)?;
        for track in tracks {
            sqlx::query("INSERT OR REPLACE INTO tracks (user_id, id, details) VALUES (?, ?, ?)")
                .bind(&user_id)
                .bind(track.id.value())
                .bind(to_json(&StoredTrack::from(track))?)
                .execute(&mut *transaction)
                .await
                .map_err(db_err)?;
        }
        sqlx::query("UPDATE library_connections SET refreshed_at = ? WHERE user_id = ?")
            .bind(Utc::now().timestamp_millis())
            .bind(&user_id)
            .execute(&mut *transaction)
            .await
            .map_err(db_err)?;
        transaction.commit().await.map_err(db_err)
    }

    async fn tracks(&self, user_id: &UserId) -> Result<Vec<Track>, DomainError> {
        let rows: Vec<String> =
            sqlx::query_scalar("SELECT details FROM tracks WHERE user_id = ? ORDER BY id")
                .bind(user_id.to_string())
                .fetch_all(&self.pool)
                .await
                .map_err(db_err)?;
        rows.iter()
            .map(|row| from_json::<StoredTrack>(row).map(Track::from))
            .collect()
    }

    async fn refreshed_at(&self, user_id: &UserId) -> Result<Option<DateTime<Utc>>, DomainError> {
        let refreshed_at: Option<Option<i64>> =
            sqlx::query_scalar("SELECT refreshed_at FROM library_connections WHERE user_id = ?")
                .bind(user_id.to_string())
                .fetch_optional(&self.pool)
                .await
                .map_err(db_err)?;
        refreshed_at.flatten().map(instant).transpose()
    }
}

#[async_trait::async_trait]
impl MeasuredGainPort for SqliteLibraryRepository {
    async fn find(&self, user_id: &UserId, id: &TrackId) -> Result<Option<Gain>, DomainError> {
        let decibels: Option<f64> = sqlx::query_scalar(
            "SELECT decibels FROM measured_gains WHERE user_id = ? AND track_id = ?",
        )
        .bind(user_id.to_string())
        .bind(id.value())
        .fetch_optional(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(decibels.map(Gain::new))
    }

    async fn save(&self, user_id: &UserId, id: &TrackId, gain: Gain) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT OR REPLACE INTO measured_gains (user_id, track_id, decibels) VALUES (?, ?, ?)",
        )
        .bind(user_id.to_string())
        .bind(id.value())
        .bind(gain.value())
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }
}
