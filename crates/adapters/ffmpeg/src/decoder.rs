use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::process::{Child, ChildStdout, Command};

use domain::errors::DomainError;
use domain::ports::PcmSourcePort;
use domain::track::Gain;

use crate::engine::{PROGRAM, missing_pipe, unavailable};

pub const PCM_CHUNK_BYTES: usize = 17_640;

pub struct Decoder {
    process: Child,
    pcm: ChildStdout,
}

impl Decoder {
    pub fn open(file: &Path, start_at: Duration, gain: Gain) -> Result<Self, DomainError> {
        let mut process = Command::new(PROGRAM)
            .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-ss"])
            .arg(format!("{:.3}", start_at.as_secs_f64()))
            .arg("-i")
            .arg(file)
            .args(["-map", "0:a:0", "-vn", "-af"])
            .arg(format!("volume={:.2}dB", gain.value()))
            .args(["-ar", "44100", "-ac", "2", "-f", "s16le", "pipe:1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(unavailable)?;
        let pcm = process.stdout.take().ok_or_else(missing_pipe)?;

        Ok(Self { process, pcm })
    }

    async fn finish(&mut self) -> Result<Option<Vec<u8>>, DomainError> {
        let status = self.process.wait().await.map_err(unavailable)?;
        if status.success() {
            return Ok(None);
        }
        Err(DomainError::Unavailable(format!(
            "the song could not be decoded: {status}"
        )))
    }
}

#[async_trait::async_trait]
impl PcmSourcePort for Decoder {
    async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, DomainError> {
        let mut chunk = Vec::with_capacity(PCM_CHUNK_BYTES);

        while chunk.len() < PCM_CHUNK_BYTES {
            let missing = (PCM_CHUNK_BYTES - chunk.len()) as u64;
            let read = (&mut self.pcm)
                .take(missing)
                .read_buf(&mut chunk)
                .await
                .map_err(unavailable)?;
            if read == 0 {
                break;
            }
        }

        if chunk.is_empty() {
            return self.finish().await;
        }
        Ok(Some(chunk))
    }
}
