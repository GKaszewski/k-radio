use std::path::Path;
use std::time::Duration;

use domain::errors::DomainError;
use domain::ports::{AudioEnginePort, EncodedSourcePort, PcmSinkPort, PcmSourcePort};
use domain::track::Gain;

use crate::decoder::Decoder;
use crate::{encoder, loudness};

pub(crate) const PROGRAM: &str = "ffmpeg";

pub struct FfmpegEngine;

#[async_trait::async_trait]
impl AudioEnginePort for FfmpegEngine {
    fn decode(
        &self,
        file: &Path,
        start_at: Duration,
        gain: Gain,
    ) -> Result<Box<dyn PcmSourcePort>, DomainError> {
        Ok(Box::new(Decoder::open(file, start_at, gain)?))
    }

    fn encode(&self) -> Result<(Box<dyn PcmSinkPort>, Box<dyn EncodedSourcePort>), DomainError> {
        let (sink, source) = encoder::open()?;
        Ok((Box::new(sink), Box::new(source)))
    }

    async fn measure_gain(&self, file: &Path) -> Result<Gain, DomainError> {
        loudness::measure_gain(file).await
    }
}

pub(crate) fn unavailable(error: std::io::Error) -> DomainError {
    DomainError::Unavailable(format!("ffmpeg: {error}"))
}

pub(crate) fn missing_pipe() -> DomainError {
    DomainError::Unavailable("ffmpeg started without its pipes".into())
}
