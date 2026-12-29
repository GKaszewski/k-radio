use std::path::PathBuf;
use std::sync::Arc;

use tempfile::TempPath;

use domain::errors::DomainError;
use domain::ports::{AudioEnginePort, ClockPort, MeasuredGainPort, PcmSourcePort, SongAudioPort};
use domain::timeline::Airing;
use domain::track::{Gain, Track};
use domain::user::UserId;

use crate::library::LibraryService;

pub struct LoadedSong {
    pub track: Track,
    pub pcm: Box<dyn PcmSourcePort>,
    _file: TempPath,
}

pub struct SongLoader {
    pub library: Arc<LibraryService>,
    pub audio: Arc<dyn SongAudioPort>,
    pub engine: Arc<dyn AudioEnginePort>,
    pub gains: Arc<dyn MeasuredGainPort>,
    pub clock: Arc<dyn ClockPort>,
    pub song_folder: PathBuf,
}

impl SongLoader {
    pub async fn load_in_progress(
        &self,
        owner: &UserId,
        airing: &Airing,
    ) -> Result<LoadedSong, DomainError> {
        let file = self.fetch(owner, &airing.track).await?;
        let gain = self
            .known_gain(owner, &airing.track)
            .await
            .unwrap_or(Gain::FALLBACK);
        let position = airing.position_at(self.clock.now());
        self.open(airing.track.clone(), file, position, gain)
    }

    pub async fn load_ahead(
        &self,
        owner: &UserId,
        track: Track,
    ) -> Result<LoadedSong, DomainError> {
        let file = self.fetch(owner, &track).await?;
        let gain = match self.known_gain(owner, &track).await {
            Some(gain) => gain,
            None => self.measure(owner, &track, &file).await,
        };
        self.open(track, file, std::time::Duration::ZERO, gain)
    }

    fn open(
        &self,
        track: Track,
        file: TempPath,
        position: std::time::Duration,
        gain: Gain,
    ) -> Result<LoadedSong, DomainError> {
        let pcm = self.engine.decode(&file, position, gain)?;
        Ok(LoadedSong {
            track,
            pcm,
            _file: file,
        })
    }

    async fn fetch(&self, owner: &UserId, track: &Track) -> Result<TempPath, DomainError> {
        let login = self.library.login(owner).await?;
        let file = tempfile::Builder::new()
            .prefix("song-")
            .tempfile_in(&self.song_folder)
            .map_err(|error| {
                DomainError::Unavailable(format!("no room for the next song: {error}"))
            })?
            .into_temp_path();
        self.audio.fetch(&login, &track.id, &file).await?;
        Ok(file)
    }

    async fn known_gain(&self, owner: &UserId, track: &Track) -> Option<Gain> {
        if track.gain.is_some() {
            return track.gain;
        }
        self.gains.find(owner, &track.id).await.unwrap_or_default()
    }

    async fn measure(&self, owner: &UserId, track: &Track, file: &TempPath) -> Gain {
        let Ok(gain) = self.engine.measure_gain(file).await else {
            return Gain::FALLBACK;
        };
        if let Err(error) = self.gains.save(owner, &track.id, gain).await {
            tracing::warn!(track = track.id.value(), %error, "a measured gain was not saved");
        }
        gain
    }
}
