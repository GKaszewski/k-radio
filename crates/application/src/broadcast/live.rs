use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use bytes::Bytes;
use tokio::sync::{broadcast, watch};

use domain::listening::LinkKind;
use domain::ports::ClockPort;
use domain::timeline::Airing;

use super::channel::Channel;

const QUEUED_CHUNKS: usize = 128;
const BACKLOG_BYTES: usize = 96_000;

pub struct Live {
    audio: broadcast::Sender<Bytes>,
    backlog: Mutex<VecDeque<Bytes>>,
    on_air: watch::Sender<Option<Airing>>,
}

impl Live {
    pub fn new() -> Self {
        Self {
            audio: broadcast::channel(QUEUED_CHUNKS).0,
            backlog: Mutex::default(),
            on_air: watch::channel(None).0,
        }
    }

    pub fn publish(&self, chunk: Bytes) {
        let mut backlog = self.lock_backlog();
        backlog.push_back(chunk.clone());
        let mut held: usize = backlog.iter().map(Bytes::len).sum();
        while held > BACKLOG_BYTES {
            held -= backlog.pop_front().map_or(held, |oldest| oldest.len());
        }
        let _ = self.audio.send(chunk);
    }

    pub fn announce(&self, airing: Airing) {
        self.on_air.send_replace(Some(airing));
    }

    pub fn on_air(&self) -> Option<Airing> {
        self.on_air.borrow().clone()
    }

    pub fn has_listeners(&self) -> bool {
        self.audio.receiver_count() > 0
    }

    pub(super) fn listen(
        &self,
        channel: Arc<Channel>,
        kind: LinkKind,
        clock: Arc<dyn ClockPort>,
    ) -> Listener {
        let backlog = self.lock_backlog();
        let listener = Listener {
            backlog: backlog.iter().cloned().collect(),
            audio: self.audio.subscribe(),
            on_air: self.on_air.subscribe(),
            link_replaced: channel.watch_link(kind),
            kind,
            channel,
            clock,
        };
        if kind == LinkKind::Private {
            listener.channel.meter().device_joined(listener.clock.now());
        }
        listener
    }

    fn lock_backlog(&self) -> MutexGuard<'_, VecDeque<Bytes>> {
        self.backlog.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct Listener {
    backlog: VecDeque<Bytes>,
    audio: broadcast::Receiver<Bytes>,
    on_air: watch::Receiver<Option<Airing>>,
    link_replaced: watch::Receiver<()>,
    kind: LinkKind,
    channel: Arc<Channel>,
    clock: Arc<dyn ClockPort>,
}

impl Listener {
    pub async fn next(&mut self) -> Option<Bytes> {
        if self.link_replaced.has_changed().unwrap_or(true) {
            return None;
        }
        if let Some(chunk) = self.backlog.pop_front() {
            return Some(chunk);
        }
        tokio::select! {
            _ = self.link_replaced.changed() => None,
            chunk = self.audio.recv() => chunk.ok(),
        }
    }

    pub fn on_air(&self) -> Option<Airing> {
        self.on_air.borrow().clone()
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        if self.kind == LinkKind::Private {
            self.channel.meter().device_left(self.clock.now());
        }
    }
}
