use sqlx::SqlitePool;

use domain::errors::DomainError;
use domain::library::EncryptedCredential;
use domain::listening::{LinkDigest, StationListLink};
use domain::ports::StationListLinkPort;
use domain::user::UserId;

use super::shared::{db_err, parsed};

pub struct SqliteStationListLinkRepository {
    pool: SqlitePool,
}

impl SqliteStationListLinkRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct ListLinkRow {
    owner_id: String,
    digest: String,
    sealed_secret: Vec<u8>,
}

impl ListLinkRow {
    fn into_domain(self) -> Result<StationListLink, DomainError> {
        Ok(StationListLink {
            owner: UserId::from_uuid(parsed(&self.owner_id)?),
            digest: LinkDigest::new(self.digest),
            sealed_secret: EncryptedCredential::from_persistence(self.sealed_secret),
        })
    }
}

#[async_trait::async_trait]
impl StationListLinkPort for SqliteStationListLinkRepository {
    async fn save(&self, link: &StationListLink) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO station_list_links (owner_id, digest, sealed_secret)
             VALUES (?, ?, ?)
             ON CONFLICT(owner_id) DO UPDATE SET
                digest = excluded.digest, sealed_secret = excluded.sealed_secret",
        )
        .bind(link.owner.to_string())
        .bind(link.digest.value())
        .bind(link.sealed_secret.value())
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }

    async fn find_by_digest(
        &self,
        digest: &LinkDigest,
    ) -> Result<Option<StationListLink>, DomainError> {
        sqlx::query_as::<_, ListLinkRow>("SELECT * FROM station_list_links WHERE digest = ?")
            .bind(digest.value())
            .fetch_optional(&self.pool)
            .await
            .map_err(db_err)?
            .map(ListLinkRow::into_domain)
            .transpose()
    }

    async fn find(&self, owner: &UserId) -> Result<Option<StationListLink>, DomainError> {
        sqlx::query_as::<_, ListLinkRow>("SELECT * FROM station_list_links WHERE owner_id = ?")
            .bind(owner.to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(db_err)?
            .map(ListLinkRow::into_domain)
            .transpose()
    }
}
