use sqlx::SqlitePool;

use domain::errors::DomainError;
use domain::ports::{DirectoryEntryId, StationCommandPort, StationQueryPort};
use domain::station::{Station, StationColour, StationId, StationName};
use domain::user::UserId;

use super::shared::{db_err, from_json, instant, parsed, to_json};
use super::stored_rules::StoredRules;

pub struct SqliteStationRepository {
    pool: SqlitePool,
}

impl SqliteStationRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct StationRow {
    id: String,
    owner_id: String,
    name: String,
    colour: String,
    rules: String,
    created_at: i64,
}

impl StationRow {
    fn into_domain(self) -> Result<Station, DomainError> {
        Ok(Station {
            id: StationId::from_uuid(parsed(&self.id)?),
            owner: UserId::from_uuid(parsed(&self.owner_id)?),
            name: StationName::new(self.name)?,
            colour: StationColour::parse(&self.colour)?,
            rules: from_json::<StoredRules>(&self.rules)?.try_into()?,
            created_at: instant(self.created_at)?,
        })
    }
}

#[async_trait::async_trait]
impl StationCommandPort for SqliteStationRepository {
    async fn save(&self, station: &Station) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO stations (id, owner_id, name, colour, rules, created_at)
             VALUES (?, ?, ?, ?, ?, ?)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name, colour = excluded.colour, rules = excluded.rules",
        )
        .bind(station.id.to_string())
        .bind(station.owner.to_string())
        .bind(station.name.value())
        .bind(station.colour.name())
        .bind(to_json(&StoredRules::from(&station.rules))?)
        .bind(station.created_at.timestamp_millis())
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }

    async fn delete(&self, id: &StationId) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM stations WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn remember_directory_entry(
        &self,
        id: &StationId,
        entry: Option<&DirectoryEntryId>,
    ) -> Result<(), DomainError> {
        sqlx::query("UPDATE stations SET directory_entry = ? WHERE id = ?")
            .bind(entry.map(|entry| entry.0.as_str()))
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl StationQueryPort for SqliteStationRepository {
    async fn find(&self, id: &StationId) -> Result<Option<Station>, DomainError> {
        sqlx::query_as::<_, StationRow>("SELECT * FROM stations WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(db_err)?
            .map(StationRow::into_domain)
            .transpose()
    }

    async fn owned_by(&self, user_id: &UserId) -> Result<Vec<Station>, DomainError> {
        sqlx::query_as::<_, StationRow>(
            "SELECT * FROM stations WHERE owner_id = ? ORDER BY created_at",
        )
        .bind(user_id.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?
        .into_iter()
        .map(StationRow::into_domain)
        .collect()
    }

    async fn directory_entry(
        &self,
        id: &StationId,
    ) -> Result<Option<DirectoryEntryId>, DomainError> {
        let entry: Option<Option<String>> =
            sqlx::query_scalar("SELECT directory_entry FROM stations WHERE id = ?")
                .bind(id.to_string())
                .fetch_optional(&self.pool)
                .await
                .map_err(db_err)?;
        Ok(entry.flatten().map(DirectoryEntryId))
    }
}
