use std::time::Duration;

use tokio::time::Instant;

const PCM_BYTES_PER_SECOND: u64 = 176_400;
const MICROSECONDS_PER_SECOND: u64 = 1_000_000;
const LEAD: Duration = Duration::from_secs(3);

#[derive(Default)]
pub struct Pacer {
    started: Option<Instant>,
    sent: u64,
}

impl Pacer {
    pub async fn wait(&mut self, bytes: usize) {
        let runs_out_at = self.runs_out_at();
        tokio::time::sleep_until(runs_out_at - LEAD.min(self.sent_duration())).await;
        self.sent += bytes as u64;
    }

    pub async fn wait_until_audio_runs_out(&mut self) {
        tokio::time::sleep_until(self.runs_out_at()).await;
    }

    fn runs_out_at(&mut self) -> Instant {
        let started = *self.started.get_or_insert_with(Instant::now);
        started + self.sent_duration()
    }

    fn sent_duration(&self) -> Duration {
        Duration::from_micros(self.sent * MICROSECONDS_PER_SECOND / PCM_BYTES_PER_SECOND)
    }
}
