use sqlx::SqlitePool;

use domain::errors::DomainError;
use domain::library::EncryptedCredential;
use domain::listening::{LinkDigest, LinkKind, ListeningLink};
use domain::ports::{ListeningLinkCommandPort, ListeningLinkQueryPort};
use domain::station::StationId;

use super::shared::{db_err, parsed};

pub struct SqliteListeningLinkRepository {
    pool: SqlitePool,
}

impl SqliteListeningLinkRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct LinkRow {
    station_id: String,
    kind: String,
    digest: String,
    sealed_secret: Vec<u8>,
}

impl LinkRow {
    fn into_domain(self) -> Result<ListeningLink, DomainError> {
        Ok(ListeningLink {
            station_id: StationId::from_uuid(parsed(&self.station_id)?),
            kind: LinkKind::parse(&self.kind)?,
            digest: LinkDigest::new(self.digest),
            sealed_secret: EncryptedCredential::from_persistence(self.sealed_secret),
        })
    }
}

#[async_trait::async_trait]
impl ListeningLinkCommandPort for SqliteListeningLinkRepository {
    async fn save(&self, link: &ListeningLink) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO listening_links (station_id, kind, digest, sealed_secret)
             VALUES (?, ?, ?, ?)
             ON CONFLICT(station_id, kind) DO UPDATE SET
                digest = excluded.digest, sealed_secret = excluded.sealed_secret",
        )
        .bind(link.station_id.to_string())
        .bind(link.kind.name())
        .bind(link.digest.value())
        .bind(link.sealed_secret.value())
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl ListeningLinkQueryPort for SqliteListeningLinkRepository {
    async fn find_by_digest(
        &self,
        digest: &LinkDigest,
    ) -> Result<Option<ListeningLink>, DomainError> {
        sqlx::query_as::<_, LinkRow>("SELECT * FROM listening_links WHERE digest = ?")
            .bind(digest.value())
            .fetch_optional(&self.pool)
            .await
            .map_err(db_err)?
            .map(LinkRow::into_domain)
            .transpose()
    }

    async fn find(
        &self,
        station_id: &StationId,
        kind: LinkKind,
    ) -> Result<Option<ListeningLink>, DomainError> {
        sqlx::query_as::<_, LinkRow>(
            "SELECT * FROM listening_links WHERE station_id = ? AND kind = ?",
        )
        .bind(station_id.to_string())
        .bind(kind.name())
        .fetch_optional(&self.pool)
        .await
        .map_err(db_err)?
        .map(LinkRow::into_domain)
        .transpose()
    }
}
