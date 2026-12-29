use std::sync::Arc;

use domain::errors::DomainError;
use domain::library::CredentialCipher;
use domain::listening::{LinkKind, ListeningLink};
use domain::ports::{
    LinkSecretPort, ListeningLinkCommandPort, ListeningLinkQueryPort, RandomPort,
    StationCommandPort, StationQueryPort,
};
use domain::station::{Station, StationColour, StationId, StationName, StationRules};
use domain::timeline::{Pool, RepeatLimits};
use domain::track::Track;
use domain::user::UserId;

use crate::broadcast::{Broadcaster, Listener};
use crate::library::LibraryService;

use super::StationDirectory;

const SAMPLE_SONGS: usize = 5;

pub struct StationDraft {
    pub name: StationName,
    pub colour: StationColour,
    pub rules: StationRules,
}

pub struct Preview {
    pub pool: Pool,
    pub samples: Vec<Track>,
    pub limits: RepeatLimits,
}

pub struct StationServiceDeps {
    pub commands: Arc<dyn StationCommandPort>,
    pub queries: Arc<dyn StationQueryPort>,
    pub link_commands: Arc<dyn ListeningLinkCommandPort>,
    pub link_queries: Arc<dyn ListeningLinkQueryPort>,
    pub secrets: Arc<dyn LinkSecretPort>,
    pub cipher: Arc<dyn CredentialCipher>,
    pub random: Arc<dyn RandomPort>,
    pub library: Arc<LibraryService>,
    pub broadcaster: Arc<Broadcaster>,
    pub directory: Arc<StationDirectory>,
    pub public_url: String,
}

pub struct StationService {
    deps: StationServiceDeps,
}

impl StationService {
    pub fn new(deps: StationServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn owned_by(&self, user_id: &UserId) -> Result<Vec<Station>, DomainError> {
        self.deps.queries.owned_by(user_id).await
    }

    pub async fn find(&self, user_id: &UserId, id: &StationId) -> Result<Station, DomainError> {
        self.deps
            .queries
            .find(id)
            .await?
            .filter(|station| station.owner == *user_id)
            .ok_or_else(|| DomainError::NotFound("station not found".into()))
    }

    pub async fn preview(
        &self,
        user_id: &UserId,
        rules: &StationRules,
    ) -> Result<Preview, DomainError> {
        let pool = self.deps.library.pool(user_id, rules).await?;
        let limits = RepeatLimits::for_pool(&rules.spacing, &pool);
        let samples = self.samples(&pool);
        Ok(Preview {
            pool,
            samples,
            limits,
        })
    }

    pub async fn create(
        &self,
        user_id: &UserId,
        draft: StationDraft,
    ) -> Result<Station, DomainError> {
        self.require_songs(user_id, &draft.rules).await?;
        let station = Station::new(user_id.clone(), draft.name, draft.colour, draft.rules);
        self.deps.commands.save(&station).await?;
        self.issue_link(&station.id, LinkKind::Private).await?;
        self.issue_link(&station.id, LinkKind::Share).await?;
        self.publish_or_warn(&station).await;
        Ok(station)
    }

    pub async fn update(
        &self,
        user_id: &UserId,
        id: &StationId,
        draft: StationDraft,
    ) -> Result<Station, DomainError> {
        let mut station = self.find(user_id, id).await?;
        self.require_songs(user_id, &draft.rules).await?;
        let has_new_rules = station.rules != draft.rules;
        station.name = draft.name;
        station.colour = draft.colour;
        station.rules = draft.rules;
        self.deps.commands.save(&station).await?;
        if has_new_rules {
            self.deps.broadcaster.rules_changed(id).await;
        }
        self.publish_or_warn(&station).await;
        Ok(station)
    }

    pub async fn delete(&self, user_id: &UserId, id: &StationId) -> Result<(), DomainError> {
        self.find(user_id, id).await?;
        if let Err(error) = self.deps.directory.withdraw(user_id, id).await {
            tracing::warn!(station = %id, %error, "the station is still listed in the library");
        }
        self.deps.commands.delete(id).await?;
        self.deps.broadcaster.close(id).await;
        Ok(())
    }

    pub async fn link_url(
        &self,
        user_id: &UserId,
        id: &StationId,
        kind: LinkKind,
    ) -> Result<String, DomainError> {
        self.find(user_id, id).await?;
        self.url_of(id, kind).await
    }

    pub async fn replace_link(
        &self,
        user_id: &UserId,
        id: &StationId,
        kind: LinkKind,
    ) -> Result<String, DomainError> {
        let station = self.find(user_id, id).await?;
        self.issue_link(id, kind).await?;
        self.deps.broadcaster.link_replaced(id, kind).await;
        if kind == LinkKind::Private {
            self.publish_or_warn(&station).await;
        }
        self.url_of(id, kind).await
    }

    pub async fn listen(&self, secret: &str) -> Result<(Station, Option<Listener>), DomainError> {
        let unknown = || DomainError::NotFound("station not found".into());
        let digest = self.deps.secrets.digest(secret);
        let link = self
            .deps
            .link_queries
            .find_by_digest(&digest)
            .await?
            .ok_or_else(unknown)?;
        let station = self
            .deps
            .queries
            .find(&link.station_id)
            .await?
            .ok_or_else(unknown)?;
        let listener = self.deps.broadcaster.join(&station, link.kind).await?;
        Ok((station, listener))
    }

    pub async fn list_in_directory(
        &self,
        user_id: &UserId,
        is_on: bool,
    ) -> Result<(), DomainError> {
        self.deps.directory.switch(user_id, is_on).await?;
        self.publish_all(user_id).await
    }

    pub async fn publish_all(&self, user_id: &UserId) -> Result<(), DomainError> {
        for station in self.owned_by(user_id).await? {
            self.publish(&station).await?;
        }
        Ok(())
    }

    fn samples(&self, pool: &Pool) -> Vec<Track> {
        let mut left: Vec<&Track> = pool.tracks().iter().collect();
        let count = left.len().min(SAMPLE_SONGS);
        (0..count)
            .map(|_| left.swap_remove(self.deps.random.below(left.len())).clone())
            .collect()
    }

    async fn require_songs(
        &self,
        user_id: &UserId,
        rules: &StationRules,
    ) -> Result<(), DomainError> {
        if self.deps.library.pool(user_id, rules).await?.is_empty() {
            return Err(DomainError::InvalidInput(
                "no songs in your library match these rules".into(),
            ));
        }
        Ok(())
    }

    async fn issue_link(&self, id: &StationId, kind: LinkKind) -> Result<(), DomainError> {
        let secret = self.deps.secrets.generate();
        let link = ListeningLink {
            station_id: id.clone(),
            kind,
            digest: self.deps.secrets.digest(&secret),
            sealed_secret: self.deps.cipher.encrypt(secret.as_bytes())?,
        };
        self.deps.link_commands.save(&link).await
    }

    async fn url_of(&self, id: &StationId, kind: LinkKind) -> Result<String, DomainError> {
        let link = self
            .deps
            .link_queries
            .find(id, kind)
            .await?
            .ok_or_else(|| DomainError::NotFound("listening link not found".into()))?;
        let secret = String::from_utf8(self.deps.cipher.decrypt(&link.sealed_secret)?)
            .map_err(|_| DomainError::InvalidInput("the stored link is damaged".into()))?;
        Ok(format!("{}/listen/{secret}.mp3", self.deps.public_url))
    }

    async fn publish(&self, station: &Station) -> Result<(), DomainError> {
        let url = self.url_of(&station.id, LinkKind::Private).await?;
        self.deps.directory.publish(station, &url).await
    }

    async fn publish_or_warn(&self, station: &Station) {
        if let Err(error) = self.publish(station).await {
            tracing::warn!(station = %station.id, %error, "the station list was not updated");
        }
    }
}
