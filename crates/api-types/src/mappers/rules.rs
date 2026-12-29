use std::time::Duration;

use domain::chart::{ChartMonth, ChartPeriod};
use domain::library::PlaylistId;
use domain::station::{ChartRule, Exclusion, Source, Spacing, StationRules, YearRange};
use domain::track::Genre;

use crate::errors::ApiValidationError;
use crate::requests::{RulesBody, SelectorBody};

const SECONDS_PER_MINUTE: u64 = 60;
const FIRST_OPEN_YEAR: u16 = u16::MIN;
const LAST_OPEN_YEAR: u16 = u16::MAX;
const MOST_SELECTORS: usize = 200;

impl TryFrom<RulesBody> for StationRules {
    type Error = ApiValidationError;

    fn try_from(body: RulesBody) -> Result<Self, Self::Error> {
        if body.play_from.len() + body.never_play.len() + body.genres.len() > MOST_SELECTORS {
            return Err(ApiValidationError::Invalid(format!(
                "a station can use at most {MOST_SELECTORS} artists, playlists and genres"
            )));
        }

        Ok(Self {
            play_from: body
                .play_from
                .into_iter()
                .map(source)
                .collect::<Result<_, _>>()?,
            years: years(body.first_year, body.last_year)?,
            genres: body.genres.into_iter().map(Genre::new).collect(),
            never_play: body.never_play.into_iter().map(exclusion).collect(),
            spacing: Spacing::new(
                minutes(body.artist_rest_minutes),
                minutes(body.song_rest_minutes),
            )?,
            chart: chart(body.chart_peak, body.chart_from, body.chart_to)?,
        })
    }
}

impl From<&StationRules> for RulesBody {
    fn from(rules: &StationRules) -> Self {
        Self {
            play_from: rules
                .play_from
                .iter()
                .map(|source| match source {
                    Source::Artist(name) => SelectorBody::Artist(name.clone()),
                    Source::Playlist(id) => SelectorBody::Playlist(id.value().to_string()),
                })
                .collect(),
            first_year: rules
                .years
                .map(|years| years.from())
                .filter(|year| *year != FIRST_OPEN_YEAR),
            last_year: rules
                .years
                .map(|years| years.to())
                .filter(|year| *year != LAST_OPEN_YEAR),
            genres: rules
                .genres
                .iter()
                .map(|genre| genre.value().to_string())
                .collect(),
            never_play: rules
                .never_play
                .iter()
                .map(|exclusion| match exclusion {
                    Exclusion::Artist(name) => SelectorBody::Artist(name.clone()),
                    Exclusion::Playlist(id) => SelectorBody::Playlist(id.value().to_string()),
                    Exclusion::Genre(genre) => SelectorBody::Genre(genre.value().to_string()),
                })
                .collect(),
            artist_rest_minutes: whole_minutes(rules.spacing.artist()) as u32,
            song_rest_minutes: whole_minutes(rules.spacing.song()) as u32,
            chart_peak: rules.chart.map(|chart| chart.peaked_at_least()),
            chart_from: rules
                .chart
                .and_then(|chart| chart.period().from())
                .map(|month| month.to_string()),
            chart_to: rules
                .chart
                .and_then(|chart| chart.period().to())
                .map(|month| month.to_string()),
        }
    }
}

pub(super) fn whole_minutes(duration: Duration) -> u64 {
    duration.as_secs() / SECONDS_PER_MINUTE
}

fn minutes(count: u32) -> Duration {
    Duration::from_secs(u64::from(count) * SECONDS_PER_MINUTE)
}

fn years(first: Option<u16>, last: Option<u16>) -> Result<Option<YearRange>, ApiValidationError> {
    match (first, last) {
        (None, None) => Ok(None),
        (first, last) => {
            let range = YearRange::new(
                first.unwrap_or(FIRST_OPEN_YEAR),
                last.unwrap_or(LAST_OPEN_YEAR),
            )?;
            Ok(Some(range))
        }
    }
}

fn chart(
    peak: Option<u8>,
    from: Option<String>,
    to: Option<String>,
) -> Result<Option<ChartRule>, ApiValidationError> {
    let month = |text: Option<String>| text.map(|text| ChartMonth::parse(&text)).transpose();
    let period = ChartPeriod::new(month(from)?, month(to)?)?;
    match peak {
        Some(peak) => Ok(Some(ChartRule::new(peak)?.during(period))),
        None if period == ChartPeriod::default() => Ok(None),
        None => Err(ApiValidationError::Invalid(
            "a chart period needs a chart position".into(),
        )),
    }
}

fn source(selector: SelectorBody) -> Result<Source, ApiValidationError> {
    match selector {
        SelectorBody::Artist(name) => Ok(Source::Artist(name)),
        SelectorBody::Playlist(id) => Ok(Source::Playlist(PlaylistId::new(id))),
        SelectorBody::Genre(_) => Err(ApiValidationError::Invalid(
            "a station plays from artists or playlists; genres have their own field".into(),
        )),
    }
}

fn exclusion(selector: SelectorBody) -> Exclusion {
    match selector {
        SelectorBody::Artist(name) => Exclusion::Artist(name),
        SelectorBody::Playlist(id) => Exclusion::Playlist(PlaylistId::new(id)),
        SelectorBody::Genre(name) => Exclusion::Genre(Genre::new(name)),
    }
}
