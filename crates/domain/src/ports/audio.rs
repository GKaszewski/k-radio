use std::path::Path;
use std::time::Duration;

use crate::errors::DomainError;
use crate::track::Gain;

type EncoderEnds = (Box<dyn PcmSinkPort>, Box<dyn EncodedSourcePort>);

#[async_trait::async_trait]
pub trait AudioEnginePort: Send + Sync {
    fn decode(
        &self,
        file: &Path,
        start_at: Duration,
        gain: Gain,
    ) -> Result<Box<dyn PcmSourcePort>, DomainError>;

    fn encode(&self) -> Result<EncoderEnds, DomainError>;

    async fn measure_gain(&self, file: &Path) -> Result<Gain, DomainError>;
}

#[async_trait::async_trait]
pub trait PcmSourcePort: Send {
    async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, DomainError>;
}

#[async_trait::async_trait]
pub trait PcmSinkPort: Send {
    async fn write(&mut self, pcm: &[u8]) -> Result<(), DomainError>;
}

#[async_trait::async_trait]
pub trait EncodedSourcePort: Send {
    async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, DomainError>;
}
