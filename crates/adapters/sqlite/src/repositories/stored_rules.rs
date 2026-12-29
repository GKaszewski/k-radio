use std::time::Duration;

use serde::{Deserialize, Serialize};

use domain::chart::{ChartMonth, ChartPeriod};
use domain::errors::DomainError;
use domain::library::PlaylistId;
use domain::station::{ChartRule, Exclusion, Source, Spacing, StationRules, YearRange};
use domain::track::Genre;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Selector {
    Artist(String),
    Playlist(String),
    Genre(String),
}

#[derive(Serialize, Deserialize)]
pub struct StoredRules {
    play_from: Vec<Selector>,
    years: Option<(u16, u16)>,
    genres: Vec<String>,
    never_play: Vec<Selector>,
    artist_seconds: u64,
    song_seconds: u64,
    chart_peak: Option<u8>,
    chart_from: Option<(u16, u8)>,
    chart_to: Option<(u16, u8)>,
}

impl From<&StationRules> for StoredRules {
    fn from(rules: &StationRules) -> Self {
        Self {
            play_from: rules.play_from.iter().map(source).collect(),
            years: rules.years.map(|years| (years.from(), years.to())),
            genres: rules
                .genres
                .iter()
                .map(|genre| genre.value().to_string())
                .collect(),
            never_play: rules.never_play.iter().map(exclusion).collect(),
            artist_seconds: rules.spacing.artist().as_secs(),
            song_seconds: rules.spacing.song().as_secs(),
            chart_peak: rules.chart.map(|chart| chart.peaked_at_least()),
            chart_from: rules
                .chart
                .and_then(|chart| chart.period().from())
                .map(pair),
            chart_to: rules.chart.and_then(|chart| chart.period().to()).map(pair),
        }
    }
}

impl TryFrom<StoredRules> for StationRules {
    type Error = DomainError;

    fn try_from(stored: StoredRules) -> Result<Self, DomainError> {
        let period = ChartPeriod::new(month(stored.chart_from)?, month(stored.chart_to)?)?;
        Ok(Self {
            play_from: stored
                .play_from
                .into_iter()
                .filter_map(|selector| match selector {
                    Selector::Artist(name) => Some(Source::Artist(name)),
                    Selector::Playlist(id) => Some(Source::Playlist(PlaylistId::new(id))),
                    Selector::Genre(_) => None,
                })
                .collect(),
            years: stored
                .years
                .map(|(from, to)| YearRange::new(from, to))
                .transpose()?,
            genres: stored.genres.into_iter().map(Genre::new).collect(),
            never_play: stored
                .never_play
                .into_iter()
                .map(|selector| match selector {
                    Selector::Artist(name) => Exclusion::Artist(name),
                    Selector::Playlist(id) => Exclusion::Playlist(PlaylistId::new(id)),
                    Selector::Genre(name) => Exclusion::Genre(Genre::new(name)),
                })
                .collect(),
            spacing: Spacing::new(
                Duration::from_secs(stored.artist_seconds),
                Duration::from_secs(stored.song_seconds),
            )?,
            chart: stored
                .chart_peak
                .map(ChartRule::new)
                .transpose()?
                .map(|chart| chart.during(period)),
        })
    }
}

fn pair(month: ChartMonth) -> (u16, u8) {
    (month.year(), month.month())
}

fn month(stored: Option<(u16, u8)>) -> Result<Option<ChartMonth>, DomainError> {
    stored
        .map(|(year, month)| ChartMonth::new(year, month))
        .transpose()
}

fn source(source: &Source) -> Selector {
    match source {
        Source::Artist(name) => Selector::Artist(name.clone()),
        Source::Playlist(id) => Selector::Playlist(id.value().to_string()),
    }
}

fn exclusion(exclusion: &Exclusion) -> Selector {
    match exclusion {
        Exclusion::Artist(name) => Selector::Artist(name.clone()),
        Exclusion::Playlist(id) => Selector::Playlist(id.value().to_string()),
        Exclusion::Genre(genre) => Selector::Genre(genre.value().to_string()),
    }
}
