use crate::errors::DomainError;
use crate::user::UserId;

use super::EncryptedCredential;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryAddress(String);

impl LibraryAddress {
    pub fn new(address: impl Into<String>) -> Result<Self, DomainError> {
        let address = address.into().trim().trim_end_matches('/').to_string();
        let host = address
            .strip_prefix("https://")
            .or_else(|| address.strip_prefix("http://"))
            .unwrap_or_default();

        if host.is_empty() || host.contains(['@', '?', '#', ' ']) {
            return Err(DomainError::InvalidInput(
                "the library address must look like https://music.example.com".into(),
            ));
        }

        Ok(Self(address))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

#[derive(Clone)]
pub struct LibraryLogin {
    pub address: LibraryAddress,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone)]
pub struct LibraryConnection {
    pub user_id: UserId,
    pub address: LibraryAddress,
    pub username: String,
    pub password: EncryptedCredential,
    pub counts_plays: bool,
    pub publishes_stations: bool,
}

impl LibraryConnection {
    pub fn new(
        user_id: UserId,
        address: LibraryAddress,
        username: String,
        password: EncryptedCredential,
    ) -> Self {
        Self {
            user_id,
            address,
            username,
            password,
            counts_plays: true,
            publishes_stations: false,
        }
    }
}
