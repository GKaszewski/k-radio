#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SongKey {
    title: String,
    artist: String,
}

impl SongKey {
    pub fn new(title: &str, artist: &str) -> Self {
        Self {
            title: title.trim().to_lowercase(),
            artist: artist.trim().to_lowercase(),
        }
    }

    pub fn artist(&self) -> &str {
        &self.artist
    }
}
