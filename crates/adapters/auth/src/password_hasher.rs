use argon2::password_hash::phc;
use argon2::{Argon2, PasswordHasher, PasswordVerifier};

use domain::errors::DomainError;

pub struct Argon2PasswordHasher;

impl domain::ports::PasswordHasherPort for Argon2PasswordHasher {
    fn hash(&self, raw_password: &str) -> Result<domain::user::PasswordHash, DomainError> {
        let hash: phc::PasswordHash = Argon2::default()
            .hash_password(raw_password.as_bytes())
            .map_err(|e| DomainError::InvalidInput(format!("failed to hash password: {e}")))?;

        Ok(domain::user::PasswordHash::new(hash.to_string()))
    }

    fn verify(
        &self,
        raw_password: &str,
        hash: &domain::user::PasswordHash,
    ) -> Result<bool, DomainError> {
        let parsed = phc::PasswordHash::new(hash.value())
            .map_err(|e| DomainError::InvalidInput(format!("invalid password hash: {e}")))?;

        Ok(Argon2::default()
            .verify_password(raw_password.as_bytes(), &parsed)
            .is_ok())
    }
}
