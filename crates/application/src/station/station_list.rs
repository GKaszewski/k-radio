use std::sync::Arc;

use domain::errors::DomainError;
use domain::library::CredentialCipher;
use domain::listening::{LinkKind, StationListLink};
use domain::ports::{LinkSecretPort, StationListLinkPort};
use domain::station::Station;
use domain::user::UserId;

use super::StationService;

pub struct ListedStation {
    pub station: Station,
    pub url: String,
}

pub struct StationList {
    pub links: Arc<dyn StationListLinkPort>,
    pub secrets: Arc<dyn LinkSecretPort>,
    pub cipher: Arc<dyn CredentialCipher>,
    pub stations: Arc<StationService>,
    pub public_url: String,
}

impl StationList {
    pub async fn url(&self, owner: &UserId) -> Result<Option<String>, DomainError> {
        let Some(link) = self.links.find(owner).await? else {
            return Ok(None);
        };
        let secret = String::from_utf8(self.cipher.decrypt(&link.sealed_secret)?)
            .map_err(|_| DomainError::InvalidInput("the stored link is damaged".into()))?;
        Ok(Some(self.url_with(&secret)))
    }

    pub async fn replace_link(&self, owner: &UserId) -> Result<String, DomainError> {
        let secret = self.secrets.generate();
        let link = StationListLink {
            owner: owner.clone(),
            digest: self.secrets.digest(&secret),
            sealed_secret: self.cipher.encrypt(secret.as_bytes())?,
        };
        self.links.save(&link).await?;
        Ok(self.url_with(&secret))
    }

    pub async fn open(&self, secret: &str) -> Result<Vec<ListedStation>, DomainError> {
        let digest = self.secrets.digest(secret);
        let link = self
            .links
            .find_by_digest(&digest)
            .await?
            .ok_or_else(|| DomainError::NotFound("station list not found".into()))?;

        let mut listed = Vec::new();
        for station in self.stations.owned_by(&link.owner).await? {
            let url = self
                .stations
                .link_url(&link.owner, &station.id, LinkKind::Private)
                .await;
            match url {
                Ok(url) => listed.push(ListedStation { station, url }),
                Err(error) => {
                    tracing::warn!(station = %station.id, %error, "a station is left out of the list");
                }
            }
        }
        Ok(listed)
    }

    fn url_with(&self, secret: &str) -> String {
        format!("{}/playlist/{secret}.m3u", self.public_url)
    }
}
