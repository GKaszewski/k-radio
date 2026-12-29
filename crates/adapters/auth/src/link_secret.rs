use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::RngCore;
use sha2::{Digest, Sha256};

use domain::listening::LinkDigest;
use domain::ports::LinkSecretPort;

const SECRET_BYTES: usize = 32;

pub struct RandomLinkSecret;

impl LinkSecretPort for RandomLinkSecret {
    fn generate(&self) -> String {
        let mut secret = [0u8; SECRET_BYTES];
        rand::rng().fill_bytes(&mut secret);
        URL_SAFE_NO_PAD.encode(secret)
    }

    fn digest(&self, secret: &str) -> LinkDigest {
        LinkDigest::new(URL_SAFE_NO_PAD.encode(Sha256::digest(secret)))
    }
}
