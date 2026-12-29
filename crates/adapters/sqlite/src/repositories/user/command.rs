use sqlx::SqlitePool;

use domain::errors::DomainError;
use domain::user::User;

use super::super::shared::db_err;

pub struct SqliteUserCommandRepository {
    pool: SqlitePool,
}

impl SqliteUserCommandRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl domain::ports::UserCommandPort for SqliteUserCommandRepository {
    async fn save(&self, user: &User) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO users (id, username, email, password_hash, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?)
             ON CONFLICT(id) DO UPDATE SET
                username = excluded.username, email = excluded.email,
                password_hash = excluded.password_hash, updated_at = excluded.updated_at",
        )
        .bind(user.id().value().to_string())
        .bind(user.username().value())
        .bind(user.email().value())
        .bind(user.password_hash().value())
        .bind(user.created_at().to_rfc3339())
        .bind(user.updated_at().to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }

    async fn save_first(&self, user: &User) -> Result<(), DomainError> {
        let result = sqlx::query(
            "INSERT INTO users (id, username, email, password_hash, created_at, updated_at)
             SELECT ?, ?, ?, ?, ?, ? WHERE NOT EXISTS (SELECT 1 FROM users)",
        )
        .bind(user.id().value().to_string())
        .bind(user.username().value())
        .bind(user.email().value())
        .bind(user.password_hash().value())
        .bind(user.created_at().to_rfc3339())
        .bind(user.updated_at().to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(db_err)?;

        if result.rows_affected() == 0 {
            return Err(DomainError::Forbidden(
                "sign-up is closed on this server".into(),
            ));
        }
        Ok(())
    }
}
