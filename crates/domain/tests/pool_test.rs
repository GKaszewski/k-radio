use std::collections::{HashMap, HashSet};

use domain::library::PlaylistId;
use domain::station::{ChartRule, Exclusion, Source, StationRules, YearRange};
use domain::testing::track;
use domain::timeline::{Pool, PoolContext};
use domain::track::{Genre, Track, TrackId};

fn library() -> Vec<Track> {
    let mut nineties = track("90s", "R.E.M.", 200);
    nineties.genres = vec![Genre::new("Rock")];
    let mut film = track("film", "John Williams", 200);
    film.genres = vec![Genre::new("Soundtrack")];
    let mut undated = track("undated", "R.E.M.", 200);
    undated.year = None;
    let mut modern = track("modern", "Shakira & Bizarrap", 200);
    modern.credited_artists = vec!["Shakira".into(), "Bizarrap".into()];
    modern.year = Some(2023);
    vec![
        nineties,
        film,
        undated,
        modern,
        track("silent", "R.E.M.", 0),
    ]
}

fn context() -> PoolContext {
    PoolContext {
        playlists: HashMap::from([(
            PlaylistId::new("mine"),
            HashSet::from([TrackId::new("film"), TrackId::new("modern")]),
        )]),
        chart_peaks: HashMap::from([(TrackId::new("90s"), 4), (TrackId::new("modern"), 9)]),
    }
}

fn ids(rules: StationRules) -> Vec<String> {
    Pool::select(&rules, &library(), &context())
        .tracks()
        .iter()
        .map(|track| track.id.value().to_string())
        .collect()
}

#[test]
fn no_rules_mean_every_playable_song() {
    assert_eq!(
        ids(StationRules::default()),
        ["90s", "film", "undated", "modern"]
    );
}

#[test]
fn songs_without_a_year_do_not_match_a_year_range() {
    let years = Some(YearRange::new(1990, 1999).unwrap());
    assert_eq!(
        ids(StationRules {
            years,
            ..Default::default()
        }),
        ["90s", "film"]
    );
}

#[test]
fn genres_ignore_case() {
    let genres = vec![Genre::new("rock")];
    assert_eq!(
        ids(StationRules {
            genres,
            ..Default::default()
        }),
        ["90s"]
    );
}

#[test]
fn sources_add_up_and_years_narrow_them() {
    let play_from = vec![
        Source::Artist("r.e.m.".into()),
        Source::Playlist(PlaylistId::new("mine")),
    ];
    let everything = StationRules {
        play_from,
        ..Default::default()
    };
    assert_eq!(
        ids(everything.clone()),
        ["90s", "film", "undated", "modern"]
    );
    let years = Some(YearRange::new(1990, 1999).unwrap());
    assert_eq!(
        ids(StationRules {
            years,
            ..everything
        }),
        ["90s", "film"]
    );
}

#[test]
fn a_featured_artist_is_found() {
    let play_from = vec![Source::Artist("Bizarrap".into())];
    assert_eq!(
        ids(StationRules {
            play_from,
            ..Default::default()
        }),
        ["modern"]
    );
}

#[test]
fn never_play_wins() {
    let rules = StationRules {
        play_from: vec![Source::Playlist(PlaylistId::new("mine"))],
        never_play: vec![Exclusion::Genre(Genre::new("soundtrack"))],
        ..Default::default()
    };
    assert_eq!(ids(rules), ["modern"]);
    let never_play = vec![
        Exclusion::Playlist(PlaylistId::new("mine")),
        Exclusion::Artist("R.E.M.".into()),
    ];
    assert!(
        ids(StationRules {
            never_play,
            ..Default::default()
        })
        .is_empty()
    );
}

#[test]
fn an_unknown_playlist_holds_nothing() {
    let play_from = vec![Source::Playlist(PlaylistId::new("gone"))];
    assert!(
        ids(StationRules {
            play_from,
            ..Default::default()
        })
        .is_empty()
    );
}

#[test]
fn a_chart_keeps_songs_that_peaked_high_enough() {
    let chart = Some(ChartRule::new(5).unwrap());
    assert_eq!(
        ids(StationRules {
            chart,
            ..Default::default()
        }),
        ["90s"]
    );
}

#[test]
fn a_backwards_year_range_is_refused() {
    assert!(YearRange::new(1999, 1990).is_err());
}
