use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use tokio::task::JoinHandle;
use tokio::time::Instant;

use domain::errors::DomainError;
use domain::ports::{EncodedSourcePort, PcmSinkPort};

use super::channel::Channel;
use super::live::Live;
use super::pacer::Pacer;

const GRACE: Duration = Duration::from_secs(30);
static SILENCE_CHUNK: [u8; 17_640] = [0; 17_640];
const SILENCE_CHUNK_DURATION: Duration = Duration::from_millis(100);

#[derive(Debug)]
pub enum Interruption {
    Abandoned,
    EncoderFailed(DomainError),
}

pub struct Deck {
    pub channel: Arc<Channel>,
    pub live: Arc<Live>,
    sink: Box<dyn PcmSinkPort>,
    publisher: Publisher,
    pacer: Pacer,
    empty_since: Option<Instant>,
}

impl Deck {
    pub fn new(
        channel: Arc<Channel>,
        live: Arc<Live>,
        sink: Box<dyn PcmSinkPort>,
        encoded: Box<dyn EncodedSourcePort>,
    ) -> Self {
        let publisher = Publisher(tokio::spawn(publish_all(encoded, live.clone())));
        Self {
            channel,
            live,
            sink,
            publisher,
            pacer: Pacer::default(),
            empty_since: None,
        }
    }

    pub async fn write(&mut self, pcm: &[u8]) -> Result<(), Interruption> {
        self.pacer.wait(pcm.len()).await;
        self.send(pcm).await
    }

    pub async fn stay_silent(&mut self, duration: Duration) -> Result<(), Interruption> {
        let chunks = duration.as_millis() / SILENCE_CHUNK_DURATION.as_millis();
        for _ in 0..chunks {
            self.write(&SILENCE_CHUNK).await?;
        }
        Ok(())
    }

    pub async fn fill_until<T>(
        &mut self,
        task: &mut JoinHandle<T>,
    ) -> Result<Option<T>, Interruption> {
        loop {
            tokio::select! {
                biased;
                finished = &mut *task => return Ok(finished.ok()),
                () = self.pacer.wait_until_audio_runs_out() => {}
            }
            self.write(&SILENCE_CHUNK).await?;
        }
    }

    pub async fn finish(mut self) {
        drop(self.sink);
        let _ = (&mut self.publisher.0).await;
    }

    async fn send(&mut self, pcm: &[u8]) -> Result<(), Interruption> {
        self.sink
            .write(pcm)
            .await
            .map_err(Interruption::EncoderFailed)?;
        if self.is_abandoned().await {
            return Err(Interruption::Abandoned);
        }
        Ok(())
    }

    async fn is_abandoned(&mut self) -> bool {
        if self.live.has_listeners() {
            self.empty_since = None;
            return false;
        }
        if self.empty_since.get_or_insert_with(Instant::now).elapsed() < GRACE {
            return false;
        }

        let mut schedule = self.channel.schedule.lock().await;
        if self.live.has_listeners() {
            return false;
        }
        if is_same(&schedule.live, &self.live) {
            schedule.live = None;
        }
        true
    }
}

struct Publisher(JoinHandle<()>);

impl Drop for Publisher {
    fn drop(&mut self) {
        self.0.abort();
    }
}

pub fn is_same(current: &Option<Arc<Live>>, live: &Arc<Live>) -> bool {
    current
        .as_ref()
        .is_some_and(|current| Arc::ptr_eq(current, live))
}

async fn publish_all(mut encoded: Box<dyn EncodedSourcePort>, live: Arc<Live>) {
    while let Ok(Some(chunk)) = encoded.next_chunk().await {
        live.publish(Bytes::from(chunk));
    }
}
