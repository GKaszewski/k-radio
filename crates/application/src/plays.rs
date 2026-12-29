use std::sync::Arc;

use chrono::{DateTime, TimeDelta, Utc};

use domain::errors::DomainError;
use domain::listening::Play;
use domain::ports::{ClockPort, PlayQueuePort, PlayReportPort};

use crate::library::LibraryService;

const FIRST_RETRY_MINUTES: i64 = 1;
const LONGEST_RETRY_MINUTES: i64 = 60;
const GIVE_UP_AFTER_DAYS: i64 = 30;

pub struct PlayReporter {
    pub queue: Arc<dyn PlayQueuePort>,
    pub reports: Arc<dyn PlayReportPort>,
    pub library: Arc<LibraryService>,
    pub clock: Arc<dyn ClockPort>,
}

impl PlayReporter {
    pub async fn report_due(&self) -> Result<(), DomainError> {
        let now = self.clock.now();
        for play in self.queue.due(now).await? {
            match self.report(&play).await {
                Ok(()) => self.queue.remove(&play.id).await?,
                Err(error) if is_hopeless(&play, &error, now) => {
                    tracing::warn!(track = play.track_id.value(), %error, "gave up on a play");
                    self.queue.remove(&play.id).await?;
                }
                Err(error) => {
                    tracing::info!(track = play.track_id.value(), %error, "a play will be sent later");
                    let until = now + retry_delay(play.attempts);
                    self.queue.postpone(&play.id, until).await?;
                }
            }
        }
        Ok(())
    }

    async fn report(&self, play: &Play) -> Result<(), DomainError> {
        let login = self.library.login(&play.user_id).await?;
        self.reports
            .report(&login, &play.track_id, play.heard_at)
            .await
    }
}

fn is_hopeless(play: &Play, error: &DomainError, now: DateTime<Utc>) -> bool {
    matches!(error, DomainError::NotFound(_))
        || now - play.heard_at > TimeDelta::days(GIVE_UP_AFTER_DAYS)
}

fn retry_delay(attempts: u32) -> TimeDelta {
    let minutes = FIRST_RETRY_MINUTES.saturating_mul(2_i64.saturating_pow(attempts.min(10)));
    TimeDelta::minutes(minutes.min(LONGEST_RETRY_MINUTES))
}
