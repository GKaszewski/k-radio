use std::collections::HashMap;

use unicode_normalization::UnicodeNormalization;

use crate::track::Track;

use super::{ChartMonth, ChartPeriod};

const ARTIST_SEPARATORS: [&str; 9] = [
    ",",
    " & ",
    " x ",
    " with ",
    " featuring ",
    " feat",
    " and ",
    "•",
    " ft.",
];
const TITLE_ENDINGS: [&str; 5] = ["(", "[", " feat. ", " ft. ", " featuring "];

type Positions = Vec<(ChartMonth, u8)>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChartEntry {
    pub title: String,
    pub artist: String,
    pub best_by_month: Vec<(ChartMonth, u8)>,
}

#[derive(Debug, Default)]
pub struct ChartIndex(HashMap<(String, String), Positions>);

impl ChartIndex {
    pub fn new(entries: Vec<ChartEntry>) -> Self {
        let mut positions: HashMap<(String, String), Positions> = HashMap::new();
        for entry in entries {
            positions
                .entry(simplify(&entry.title, &entry.artist))
                .or_default()
                .extend(entry.best_by_month);
        }
        Self(positions)
    }

    pub fn best_position(&self, track: &Track, period: &ChartPeriod) -> Option<u8> {
        self.0
            .get(&simplify(&track.title, &track.artist))?
            .iter()
            .filter(|(month, _)| period.contains(*month))
            .map(|(_, position)| *position)
            .min()
    }
}

fn simplify(title: &str, artist: &str) -> (String, String) {
    let artist = letters(up_to_first(artist, &ARTIST_SEPARATORS));
    let without_article = artist.strip_prefix("the").unwrap_or(&artist).to_string();
    (letters(up_to_first(title, &TITLE_ENDINGS)), without_article)
}

fn up_to_first(text: &str, markers: &[&str]) -> String {
    let lowercase = text.to_lowercase();
    markers
        .iter()
        .filter_map(|marker| lowercase.find(marker).filter(|position| *position > 0))
        .min()
        .map_or(lowercase.clone(), |end| lowercase[..end].to_string())
}

fn letters(text: String) -> String {
    text.replace('&', "and")
        .nfkd()
        .filter(char::is_ascii_alphanumeric)
        .collect()
}
