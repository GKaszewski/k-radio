use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use domain::chart::ChartEntry;

#[derive(Deserialize)]
struct Week {
    data: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    song: String,
    artist: String,
    this_week: u8,
    peak_position: Option<u8>,
}

#[derive(Serialize, Deserialize)]
pub struct SavedEntry(String, String, u8);

impl From<SavedEntry> for ChartEntry {
    fn from(SavedEntry(title, artist, peak): SavedEntry) -> Self {
        Self {
            title,
            artist,
            peak,
        }
    }
}

pub fn best_positions(archive: &[u8]) -> serde_json::Result<Vec<SavedEntry>> {
    let weeks: Vec<Week> = serde_json::from_slice(archive)?;
    let mut peaks: HashMap<(String, String), u8> = HashMap::new();
    for row in weeks.into_iter().flat_map(|week| week.data) {
        let peak = row
            .peak_position
            .map_or(row.this_week, |peak| peak.min(row.this_week));
        peaks
            .entry((row.song, row.artist))
            .and_modify(|best| *best = peak.min(*best))
            .or_insert(peak);
    }
    Ok(peaks
        .into_iter()
        .map(|((title, artist), peak)| SavedEntry(title, artist, peak))
        .collect())
}
