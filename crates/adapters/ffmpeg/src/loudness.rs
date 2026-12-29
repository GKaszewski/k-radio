use std::path::Path;
use std::process::Stdio;

use tokio::process::Command;

use domain::errors::DomainError;
use domain::track::Gain;

use crate::engine::{PROGRAM, unavailable};

const REPLAY_GAIN_TARGET_LUFS: f64 = -18.0;
const QUIETEST_MEASURABLE_LUFS: f64 = -69.0;
const LARGEST_BOOST_DB: f64 = 6.0;

pub async fn measure_gain(file: &Path) -> Result<Gain, DomainError> {
    let output = Command::new(PROGRAM)
        .args(["-hide_banner", "-nostdin", "-i"])
        .arg(file)
        .args(["-map", "0:a:0", "-vn", "-af", "ebur128=framelog=quiet"])
        .args(["-f", "null", "-"])
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
        .map_err(unavailable)?;

    integrated_loudness(&String::from_utf8_lossy(&output.stderr))
        .filter(|loudness| *loudness > QUIETEST_MEASURABLE_LUFS)
        .map(|loudness| Gain::new((REPLAY_GAIN_TARGET_LUFS - loudness).min(LARGEST_BOOST_DB)))
        .ok_or_else(|| DomainError::Unavailable("the song's loudness could not be measured".into()))
}

fn integrated_loudness(report: &str) -> Option<f64> {
    report
        .lines()
        .rev()
        .find_map(|line| line.trim().strip_prefix("I:")?.trim().strip_suffix("LUFS"))
        .and_then(|number| number.trim().parse().ok())
}
