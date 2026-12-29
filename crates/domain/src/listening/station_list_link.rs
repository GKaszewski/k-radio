use crate::library::EncryptedCredential;
use crate::user::UserId;

use super::LinkDigest;

#[derive(Debug, Clone)]
pub struct StationListLink {
    pub owner: UserId,
    pub digest: LinkDigest,
    pub sealed_secret: EncryptedCredential,
}
