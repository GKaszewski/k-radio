use crate::library::PlaylistId;
use crate::track::Genre;

use super::{ChartRule, Exclusion, Source, Spacing, YearRange};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StationRules {
    pub play_from: Vec<Source>,
    pub years: Option<YearRange>,
    pub genres: Vec<Genre>,
    pub never_play: Vec<Exclusion>,
    pub spacing: Spacing,
    pub chart: Option<ChartRule>,
}

impl StationRules {
    pub fn playlists(&self) -> Vec<PlaylistId> {
        let wanted = self.play_from.iter().filter_map(|source| match source {
            Source::Playlist(id) => Some(id),
            Source::Artist(_) => None,
        });
        let unwanted = self
            .never_play
            .iter()
            .filter_map(|exclusion| match exclusion {
                Exclusion::Playlist(id) => Some(id),
                Exclusion::Genre(_) | Exclusion::Artist(_) => None,
            });
        wanted.chain(unwanted).cloned().collect()
    }
}
