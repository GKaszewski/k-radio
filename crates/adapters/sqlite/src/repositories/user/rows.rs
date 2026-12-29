use domain::errors::DomainError;
use domain::user::{Email, PasswordHash, User, UserData, UserId, Username};

#[derive(sqlx::FromRow)]
pub struct UserRow {
    pub id: String,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub created_at: String,
    pub updated_at: String,
}

impl UserRow {
    pub fn into_domain(self) -> Result<User, DomainError> {
        let malformed = || DomainError::InvalidInput("stored user row is malformed".into());

        Ok(User::from_persistence(UserData {
            id: UserId::from_uuid(self.id.parse().map_err(|_| malformed())?),
            username: Username::from_persistence(self.username),
            email: Email::from_persistence(self.email),
            password_hash: PasswordHash::new(self.password_hash),
            created_at: self.created_at.parse().map_err(|_| malformed())?,
            updated_at: self.updated_at.parse().map_err(|_| malformed())?,
        }))
    }
}
