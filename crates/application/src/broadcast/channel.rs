use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::watch;

use domain::listening::{HeardMeter, LinkKind};
use domain::station::StationId;
use domain::timeline::Timeline;

use super::live::Live;

pub struct Schedule {
    pub timeline: Timeline,
    pub live: Option<Arc<Live>>,
}

pub struct Channel {
    pub station_id: StationId,
    pub schedule: tokio::sync::Mutex<Schedule>,
    meter: Mutex<HeardMeter>,
    private_link: watch::Sender<()>,
    share_link: watch::Sender<()>,
    rules_version: AtomicU64,
}

impl Channel {
    pub fn new(station_id: StationId, timeline: Timeline) -> Self {
        Self {
            station_id,
            schedule: tokio::sync::Mutex::new(Schedule {
                timeline,
                live: None,
            }),
            meter: Mutex::default(),
            private_link: watch::channel(()).0,
            share_link: watch::channel(()).0,
            rules_version: AtomicU64::default(),
        }
    }

    pub fn meter(&self) -> MutexGuard<'_, HeardMeter> {
        self.meter.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn watch_link(&self, kind: LinkKind) -> watch::Receiver<()> {
        self.link(kind).subscribe()
    }

    pub fn disconnect(&self, kind: LinkKind) {
        self.link(kind).send_replace(());
    }

    pub fn rules_version(&self) -> u64 {
        self.rules_version.load(Ordering::Acquire)
    }

    pub fn rules_changed(&self) {
        self.rules_version.fetch_add(1, Ordering::AcqRel);
    }

    fn link(&self, kind: LinkKind) -> &watch::Sender<()> {
        match kind {
            LinkKind::Private => &self.private_link,
            LinkKind::Share => &self.share_link,
        }
    }
}
