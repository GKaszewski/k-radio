use std::sync::atomic::{AtomicUsize, Ordering};

use crate::errors::DomainError;
use crate::library::{CredentialCipher, EncryptedCredential};
use crate::listening::LinkDigest;
use crate::ports::LinkSecretPort;

pub struct FakeCipher;

impl CredentialCipher for FakeCipher {
    fn encrypt(&self, plaintext: &[u8]) -> Result<EncryptedCredential, DomainError> {
        let sealed = plaintext.iter().rev().copied().collect();
        Ok(EncryptedCredential::from_persistence(sealed))
    }

    fn decrypt(&self, credential: &EncryptedCredential) -> Result<Vec<u8>, DomainError> {
        Ok(credential.value().iter().rev().copied().collect())
    }
}

#[derive(Default)]
pub struct FakeLinkSecrets(AtomicUsize);

impl LinkSecretPort for FakeLinkSecrets {
    fn generate(&self) -> String {
        format!("secret{}", self.0.fetch_add(1, Ordering::SeqCst))
    }

    fn digest(&self, secret: &str) -> LinkDigest {
        LinkDigest::new(format!("digest of {secret}"))
    }
}
