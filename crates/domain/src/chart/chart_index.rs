use std::collections::HashMap;

use unicode_normalization::UnicodeNormalization;

use crate::track::Track;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChartEntry {
    pub title: String,
    pub artist: String,
    pub peak: u8,
}

#[derive(Debug, Default)]
pub struct ChartIndex(HashMap<(String, String), u8>);

impl ChartIndex {
    pub fn new(entries: Vec<ChartEntry>) -> Self {
        let mut peaks: HashMap<(String, String), u8> = HashMap::new();
        for entry in entries {
            peaks
                .entry(simplify(&entry.title, &entry.artist))
                .and_modify(|best| *best = entry.peak.min(*best))
                .or_insert(entry.peak);
        }
        Self(peaks)
    }

    pub fn peak_of(&self, track: &Track) -> Option<u8> {
        self.0.get(&simplify(&track.title, &track.artist)).copied()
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
