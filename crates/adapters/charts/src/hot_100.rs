use std::path::PathBuf;
use std::time::Duration;

use reqwest::{Client, Response};

use domain::chart::ChartEntry;
use domain::errors::DomainError;
use domain::ports::ChartPort;

use crate::archive::{SavedEntry, best_by_month};

const FRESH_FOR: Duration = Duration::from_secs(24 * 60 * 60);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const READ_TIMEOUT: Duration = Duration::from_secs(30);

pub struct Hot100Chart {
    http: Client,
    source_url: String,
    saved_copy: PathBuf,
}

impl Hot100Chart {
    pub fn new(source_url: String, saved_copy: PathBuf) -> Result<Self, DomainError> {
        let http = Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .read_timeout(READ_TIMEOUT)
            .build()
            .map_err(unavailable)?;
        Ok(Self {
            http,
            source_url,
            saved_copy,
        })
    }

    async fn download(&self) -> Result<Vec<SavedEntry>, DomainError> {
        let archive = self
            .http
            .get(&self.source_url)
            .send()
            .await
            .and_then(Response::error_for_status)
            .map_err(unavailable)?
            .bytes()
            .await
            .map_err(unavailable)?;
        let entries = tokio::task::spawn_blocking(move || best_by_month(&archive))
            .await
            .map_err(unavailable)?
            .map_err(unavailable)?;
        if entries.is_empty() {
            return Err(unavailable("it holds no weeks"));
        }
        self.save(&entries).await;
        Ok(entries)
    }

    async fn save(&self, entries: &[SavedEntry]) {
        let Ok(json) = serde_json::to_vec(entries) else {
            return;
        };
        let unfinished = self.saved_copy.with_extension("part");
        let saved = match tokio::fs::write(&unfinished, json).await {
            Ok(()) => tokio::fs::rename(&unfinished, &self.saved_copy).await,
            Err(error) => Err(error),
        };
        if let Err(error) = saved {
            tracing::warn!(%error, "the chart was not saved");
        }
    }

    async fn read_saved(&self) -> Option<Vec<SavedEntry>> {
        let json = tokio::fs::read(&self.saved_copy).await.ok()?;
        serde_json::from_slice(&json).ok()
    }

    async fn saved_copy_is_fresh(&self) -> bool {
        let Ok(details) = tokio::fs::metadata(&self.saved_copy).await else {
            return false;
        };
        details
            .modified()
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age < FRESH_FOR)
    }
}

#[async_trait::async_trait]
impl ChartPort for Hot100Chart {
    async fn entries(&self) -> Result<Vec<ChartEntry>, DomainError> {
        let saved = self.read_saved().await;
        let entries = match saved {
            Some(saved) if self.saved_copy_is_fresh().await => saved,
            Some(saved) => self.download().await.unwrap_or_else(|error| {
                tracing::warn!(%error, "using an older copy of the chart");
                saved
            }),
            None => self.download().await?,
        };
        Ok(entries.into_iter().map(ChartEntry::from).collect())
    }
}

fn unavailable(error: impl std::fmt::Display) -> DomainError {
    DomainError::Unavailable(format!("the chart could not be read: {error}"))
}
