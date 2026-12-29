use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use domain::chart::{ChartEntry, ChartMonth};

const YEAR_AND_MONTH: usize = "1998-06".len();

#[derive(Deserialize)]
struct Week {
    date: String,
    data: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    song: String,
    artist: String,
    this_week: u8,
}

#[derive(Serialize, Deserialize)]
pub struct SavedEntry(String, String, Vec<(u16, u8, u8)>);

impl From<SavedEntry> for ChartEntry {
    fn from(SavedEntry(title, artist, months): SavedEntry) -> Self {
        Self {
            title,
            artist,
            best_by_month: months
                .into_iter()
                .filter_map(|(year, month, best)| Some((ChartMonth::new(year, month).ok()?, best)))
                .collect(),
        }
    }
}

pub fn best_by_month(archive: &[u8]) -> serde_json::Result<Vec<SavedEntry>> {
    let weeks: Vec<Week> = serde_json::from_slice(archive)?;
    let mut songs: HashMap<(String, String), BTreeMap<ChartMonth, u8>> = HashMap::new();
    for week in weeks {
        let Some(month) = month_of(&week.date) else {
            continue;
        };
        for row in week.data {
            songs
                .entry((row.song, row.artist))
                .or_default()
                .entry(month)
                .and_modify(|best| *best = row.this_week.min(*best))
                .or_insert(row.this_week);
        }
    }
    Ok(songs
        .into_iter()
        .map(|((title, artist), months)| {
            let months = months
                .into_iter()
                .map(|(month, best)| (month.year(), month.month(), best))
                .collect();
            SavedEntry(title, artist, months)
        })
        .collect())
}

fn month_of(date: &str) -> Option<ChartMonth> {
    ChartMonth::parse(date.get(..YEAR_AND_MONTH)?).ok()
}
