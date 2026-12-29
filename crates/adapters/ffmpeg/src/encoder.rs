use std::process::Stdio;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

use domain::errors::DomainError;
use domain::ports::{EncodedSourcePort, PcmSinkPort};

use crate::engine::{PROGRAM, missing_pipe, unavailable};

const READ_BYTES: usize = 4_096;
const INPUT: [&str; 8] = ["-f", "s16le", "-ar", "44100", "-ac", "2", "-i", "pipe:0"];
const OUTPUT: [&str; 13] = [
    "-c:a",
    "libmp3lame",
    "-b:a",
    "192k",
    "-write_xing",
    "0",
    "-id3v2_version",
    "0",
    "-flush_packets",
    "1",
    "-f",
    "mp3",
    "pipe:1",
];

pub struct EncoderInput(ChildStdin);

pub struct EncoderOutput {
    mp3: ChildStdout,
    _process: Child,
}

pub fn open() -> Result<(EncoderInput, EncoderOutput), DomainError> {
    let mut process = Command::new(PROGRAM)
        .args(["-hide_banner", "-loglevel", "error"])
        .args(INPUT)
        .args(OUTPUT)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(unavailable)?;
    let pcm = process.stdin.take().ok_or_else(missing_pipe)?;
    let mp3 = process.stdout.take().ok_or_else(missing_pipe)?;

    Ok((
        EncoderInput(pcm),
        EncoderOutput {
            mp3,
            _process: process,
        },
    ))
}

#[async_trait::async_trait]
impl PcmSinkPort for EncoderInput {
    async fn write(&mut self, pcm: &[u8]) -> Result<(), DomainError> {
        self.0.write_all(pcm).await.map_err(unavailable)
    }
}

#[async_trait::async_trait]
impl EncodedSourcePort for EncoderOutput {
    async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, DomainError> {
        let mut chunk = Vec::with_capacity(READ_BYTES);
        let read = (&mut self.mp3)
            .take(READ_BYTES as u64)
            .read_buf(&mut chunk)
            .await
            .map_err(unavailable)?;
        Ok((read > 0).then_some(chunk))
    }
}
