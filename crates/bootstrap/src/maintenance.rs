use std::sync::Arc;
use std::time::Duration;

use chrono::{TimeDelta, Utc};
use tokio::time::MissedTickBehavior;

use application::library::LibraryService;
use application::plays::PlayReporter;
use application::station::StationService;
use domain::errors::DomainError;
use domain::ports::{AiringLogPort, LibraryConnectionQueryPort, RefreshSessionCommandPort};

const REPORT_EVERY: Duration = Duration::from_secs(30);
const REFRESH_EVERY: Duration = Duration::from_secs(60 * 60);
const REMEMBER_AIRINGS_DAYS: i64 = 8;

pub struct Maintenance {
    pub plays: PlayReporter,
    pub library: Arc<LibraryService>,
    pub stations: Arc<StationService>,
    pub connections: Arc<dyn LibraryConnectionQueryPort>,
    pub airings: Arc<dyn AiringLogPort>,
    pub sessions: Arc<dyn RefreshSessionCommandPort>,
}

impl Maintenance {
    pub async fn run(self) {
        let mut report = tokio::time::interval(REPORT_EVERY);
        let mut refresh = tokio::time::interval(REFRESH_EVERY);
        report.set_missed_tick_behavior(MissedTickBehavior::Delay);
        refresh.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                _ = report.tick() => note("sending plays", self.plays.report_due().await),
                _ = refresh.tick() => self.refresh_everything().await,
            }
        }
    }

    async fn refresh_everything(&self) {
        let connections = self.connections.all().await.unwrap_or_else(|error| {
            tracing::warn!(%error, "library connections could not be read");
            Vec::new()
        });
        for connection in connections {
            let user_id = &connection.user_id;
            let refreshed = self.library.refresh(user_id).await.map(|_| ());
            note("refreshing a library", refreshed);
            note(
                "updating listed stations",
                self.stations.publish_all(user_id).await,
            );
        }
        let earliest = Utc::now() - TimeDelta::days(REMEMBER_AIRINGS_DAYS);
        note(
            "forgetting old airings",
            self.airings.delete_before(earliest).await,
        );
        let expired = self.sessions.delete_expired().await.map(|_| ());
        note("forgetting old sessions", expired);
    }
}

fn note(task: &str, result: Result<(), DomainError>) {
    if let Err(error) = result {
        tracing::warn!(task, %error, "a background task failed and will be repeated");
    }
}
