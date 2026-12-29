use crate::library::EncryptedCredential;
use crate::station::StationId;

use super::LinkKind;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LinkDigest(String);

impl LinkDigest {
    pub fn new(digest: impl Into<String>) -> Self {
        Self(digest.into())
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone)]
pub struct ListeningLink {
    pub station_id: StationId,
    pub kind: LinkKind,
    pub digest: LinkDigest,
    pub sealed_secret: EncryptedCredential,
}
