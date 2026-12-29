use std::sync::Arc;
use std::time::Duration;

use tokio::task::JoinHandle;

use domain::errors::DomainError;
use domain::timeline::Airing;

use super::broadcaster::Broadcaster;
use super::channel::Channel;
use super::deck::{Deck, Interruption};
use super::live::Live;
use super::loader::LoadedSong;

const FAILURES_BEFORE_SILENCE: u32 = 3;
const SHORTEST_PAUSE: Duration = Duration::from_secs(5);
const LONGEST_PAUSE: Duration = Duration::from_secs(60);

type Loading = JoinHandle<Result<Option<LoadedSong>, DomainError>>;

pub struct Show {
    broadcaster: Arc<Broadcaster>,
    deck: Deck,
    failures: u32,
}

struct Preparation {
    task: Loading,
    rules_version: u64,
}

impl Drop for Preparation {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Show {
    pub fn open(
        broadcaster: Arc<Broadcaster>,
        channel: Arc<Channel>,
        live: Arc<Live>,
    ) -> Result<Self, DomainError> {
        let (sink, encoded) = broadcaster.engine().encode()?;
        Ok(Self {
            broadcaster,
            deck: Deck::new(channel, live, sink, encoded),
            failures: 0,
        })
    }

    pub async fn run(mut self, airing: Airing) -> Result<(), Interruption> {
        let first = self
            .broadcaster
            .load_in_progress(&self.deck.channel, &airing)
            .await;
        let mut next = self.prepare_next();
        self.play_or_note(first, &mut next).await?;

        loop {
            if self.failures >= FAILURES_BEFORE_SILENCE {
                self.deck.stay_silent(pause_after(self.failures)).await?;
            }
            let loaded = self.deck.fill_until(&mut next.task).await?;
            if next.rules_version != self.deck.channel.rules_version() {
                next = self.prepare_next();
                continue;
            }

            let song = match loaded {
                Some(Ok(None)) => {
                    self.deck.finish().await;
                    return Ok(());
                }
                Some(Ok(Some(song))) => Ok(song),
                Some(Err(error)) => Err(error),
                None => Err(DomainError::Unavailable("loading was interrupted".into())),
            };
            if let Ok(song) = &song {
                let airing = self
                    .broadcaster
                    .begin(&self.deck.channel, song.track.clone())
                    .await;
                self.deck.live.announce(airing);
            }
            next = self.prepare_next();
            self.play_or_note(song, &mut next).await?;
        }
    }

    async fn play_or_note(
        &mut self,
        song: Result<LoadedSong, DomainError>,
        next: &mut Preparation,
    ) -> Result<(), Interruption> {
        let outcome = match song {
            Ok(song) => self.play(song, next).await?,
            Err(error) => Err(error),
        };
        match outcome {
            Ok(()) => self.failures = 0,
            Err(error) => {
                self.failures += 1;
                tracing::warn!(station = %self.deck.channel.station_id, %error, "a song was skipped");
            }
        }
        Ok(())
    }

    async fn play(
        &mut self,
        mut song: LoadedSong,
        next: &mut Preparation,
    ) -> Result<Result<(), DomainError>, Interruption> {
        let mut has_played = false;

        loop {
            let chunk = match song.pcm.next_chunk().await {
                Ok(Some(chunk)) => chunk,
                Ok(None) if has_played => return Ok(Ok(())),
                Ok(None) => {
                    let reason = format!("song {} has no audio", song.track.id.value());
                    return Ok(Err(DomainError::Unavailable(reason)));
                }
                Err(error) => return Ok(Err(error)),
            };

            has_played = true;
            self.deck.write(&chunk).await?;
            self.broadcaster
                .count_play(&self.deck.channel, &song.track)
                .await;
            if next.rules_version != self.deck.channel.rules_version() {
                *next = self.prepare_next();
            }
        }
    }

    fn prepare_next(&self) -> Preparation {
        let rules_version = self.deck.channel.rules_version();
        let broadcaster = self.broadcaster.clone();
        let channel = self.deck.channel.clone();
        Preparation {
            task: tokio::spawn(async move { broadcaster.load_next(&channel).await }),
            rules_version,
        }
    }
}

fn pause_after(failures: u32) -> Duration {
    let doublings = failures.saturating_sub(FAILURES_BEFORE_SILENCE).min(4);
    (SHORTEST_PAUSE * 2_u32.pow(doublings)).min(LONGEST_PAUSE)
}
