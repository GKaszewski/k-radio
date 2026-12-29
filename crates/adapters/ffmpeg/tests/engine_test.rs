use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use domain::ports::{AudioEnginePort, PcmSourcePort};
use domain::track::Gain;
use ffmpeg::FfmpegEngine;

const PCM_BYTES_PER_SECOND: usize = 176_400;
const UNCHANGED: Gain = Gain::FALLBACK;

fn tone(folder: &Path, seconds: u32, volume_db: i32) -> PathBuf {
    let file = folder.join(format!("tone{seconds}{volume_db}.flac"));
    let status = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-nostdin", "-y", "-f", "lavfi", "-i"])
        .arg(format!("sine=frequency=440:duration={seconds}"))
        .args(["-af", &format!("volume={volume_db}dB"), "-ac", "2"])
        .arg(&file)
        .status()
        .unwrap();
    assert!(status.success());
    file
}

async fn read_all(mut source: Box<dyn PcmSourcePort>) -> Vec<u8> {
    let mut pcm = Vec::new();
    while let Some(chunk) = source.next_chunk().await.unwrap() {
        assert_eq!(chunk.len() % 4, 0);
        pcm.extend(chunk);
    }
    pcm
}

#[tokio::test]
async fn decodes_to_the_agreed_format() {
    let folder = tempfile::tempdir().unwrap();
    let file = tone(folder.path(), 2, 0);
    let source = FfmpegEngine
        .decode(&file, Duration::ZERO, UNCHANGED)
        .unwrap();
    assert_eq!(read_all(source).await.len(), 2 * PCM_BYTES_PER_SECOND);
}

#[tokio::test]
async fn starts_in_the_middle() {
    let folder = tempfile::tempdir().unwrap();
    let file = tone(folder.path(), 6, 0);
    let source = FfmpegEngine
        .decode(&file, Duration::from_secs(2), UNCHANGED)
        .unwrap();
    assert_eq!(read_all(source).await.len(), 4 * PCM_BYTES_PER_SECOND);
}

#[tokio::test]
async fn a_broken_file_is_an_error() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("broken.flac");
    std::fs::write(&file, "this is not audio").unwrap();
    let mut source = FfmpegEngine
        .decode(&file, Duration::ZERO, UNCHANGED)
        .unwrap();
    assert!(source.next_chunk().await.is_err());
    assert!(FfmpegEngine.measure_gain(&file).await.is_err());
}

#[tokio::test]
async fn encodes_constant_mp3() {
    let (mut sink, mut source) = FfmpegEngine.encode().unwrap();
    sink.write(&vec![0; 2 * PCM_BYTES_PER_SECOND])
        .await
        .unwrap();
    drop(sink);
    let mut mp3 = Vec::new();
    while let Some(chunk) = source.next_chunk().await.unwrap() {
        mp3.extend(chunk);
    }
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("out.mp3");
    std::fs::write(&file, &mp3).unwrap();
    let report = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries"])
        .args([
            "stream=codec_name,sample_rate,channels,bit_rate",
            "-of",
            "csv=p=0",
        ])
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&report.stdout).trim(),
        "mp3,44100,2,192000"
    );
}

#[tokio::test]
async fn a_quieter_file_gets_more_gain() {
    let folder = tempfile::tempdir().unwrap();
    let loud = FfmpegEngine
        .measure_gain(&tone(folder.path(), 3, 10))
        .await
        .unwrap();
    let quiet = FfmpegEngine
        .measure_gain(&tone(folder.path(), 3, 5))
        .await
        .unwrap();
    assert!(
        (quiet.value() - loud.value() - 5.0).abs() < 0.3,
        "{quiet:?} {loud:?}"
    );
}
