use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};

use domain::station::Spacing;
use domain::testing::{FixedRandom, track};
use domain::timeline::{Pool, RepeatLimits, Timeline};

const HOUR: Duration = Duration::from_secs(3600);

fn noon() -> DateTime<Utc> {
    "2026-12-29T12:00:00Z".parse().unwrap()
}

fn pool_of(songs: usize, artists: usize) -> Pool {
    Pool::new(
        (0..songs)
            .map(|n| track(&n.to_string(), &format!("Artist {}", n % artists), 200))
            .collect(),
    )
}

fn play_on(pool: &Pool, count: usize, random: usize) -> Vec<domain::timeline::Airing> {
    let mut timeline = Timeline::default();
    let mut now = noon();
    (0..count)
        .map(|_| {
            let track = timeline
                .upcoming(pool, &Spacing::default(), &FixedRandom(random))
                .unwrap();
            let airing = timeline.play(track, now);
            now = airing.ends_at();
            airing
        })
        .collect()
}

#[test]
fn tuning_in_twice_gives_the_same_airing() {
    let (pool, spacing) = (pool_of(10, 5), Spacing::default());
    let mut timeline = Timeline::default();
    let first = timeline.tune_in(noon(), &pool, &spacing, &FixedRandom(3));
    let later = noon() + TimeDelta::seconds(5);
    assert_eq!(
        first,
        timeline.tune_in(later, &pool, &spacing, &FixedRandom(4))
    );
}

#[test]
fn the_first_listener_lands_inside_a_song() {
    let mut timeline = Timeline::default();
    let airing = timeline
        .tune_in(
            noon(),
            &pool_of(1, 1),
            &Spacing::default(),
            &FixedRandom(90),
        )
        .unwrap();
    assert_eq!(airing.position_at(noon()), Duration::from_secs(90));
}

#[test]
fn after_a_long_silence_now_is_inside_a_song() {
    let (pool, spacing) = (pool_of(10, 5), Spacing::default());
    let mut timeline = Timeline::default();
    timeline.tune_in(noon(), &pool, &spacing, &FixedRandom(1));
    let much_later = noon() + TimeDelta::days(7);
    let airing = timeline.tune_in(much_later, &pool, &spacing, &FixedRandom(1));
    assert!(airing.unwrap().covers(much_later));
}

#[test]
fn the_upcoming_song_is_the_one_that_plays() {
    let (pool, spacing) = (pool_of(10, 5), Spacing::default());
    let mut timeline = Timeline::default();
    timeline.tune_in(noon(), &pool, &spacing, &FixedRandom(1));
    let planned = timeline.upcoming(&pool, &spacing, &FixedRandom(2)).unwrap();
    assert_eq!(
        timeline.upcoming(&pool, &spacing, &FixedRandom(7)).unwrap(),
        planned
    );
    let later = noon() + TimeDelta::seconds(300);
    let airing = timeline.play(planned.clone(), later);
    assert_eq!((airing.track, airing.starts_at), (planned, later));
}

#[test]
fn a_planned_song_that_left_the_pool_is_not_played() {
    let (pool, spacing) = (pool_of(10, 5), Spacing::default());
    let mut timeline = Timeline::default();
    timeline.tune_in(noon(), &pool, &spacing, &FixedRandom(1));
    let planned = timeline.upcoming(&pool, &spacing, &FixedRandom(2)).unwrap();
    let smaller = Pool::new(
        pool.tracks()
            .iter()
            .filter(|t| **t != planned)
            .cloned()
            .collect(),
    );
    let replacement = timeline.upcoming(&smaller, &spacing, &FixedRandom(2));
    assert_ne!(replacement.unwrap(), planned);
}

#[test]
fn an_empty_pool_goes_off_air() {
    let mut timeline = Timeline::default();
    let airing = timeline.tune_in(
        noon(),
        &Pool::default(),
        &Spacing::default(),
        &FixedRandom(0),
    );
    assert_eq!(airing, None);
}

#[test]
fn a_large_station_keeps_both_limits_exactly() {
    let airings = play_on(&pool_of(1000, 100), 600, 0);
    for (index, airing) in airings.iter().enumerate() {
        for earlier in &airings[..index] {
            let rest = (airing.starts_at - earlier.ends_at())
                .to_std()
                .unwrap_or_default();
            assert!(airing.track.artist != earlier.track.artist || rest >= HOUR);
            assert!(airing.track.id != earlier.track.id || rest >= 24 * HOUR);
        }
    }
}

#[test]
fn a_small_station_never_plays_an_artist_twice_in_a_row() {
    for random in 0..20 {
        let airings = play_on(&pool_of(138, 14), 500, random);
        assert!(
            airings
                .windows(2)
                .all(|pair| pair[0].track.artist != pair[1].track.artist)
        );
    }
}

#[test]
fn two_artists_still_alternate() {
    let airings = play_on(&pool_of(4, 2), 50, 0);
    assert!(
        airings
            .windows(2)
            .all(|pair| pair[0].track.artist != pair[1].track.artist)
    );
}

#[test]
fn a_single_song_keeps_playing() {
    assert_eq!(play_on(&pool_of(1, 1), 3, 0).len(), 3);
}

#[test]
fn the_same_song_on_two_albums_counts_as_one() {
    let mut twin = track("a", "R.E.M.", 200);
    twin.id = domain::track::TrackId::new("twin");
    let pool = Pool::new(vec![
        track("a", "R.E.M.", 200),
        twin,
        track("b", "R.E.M.", 200),
        track("c", "R.E.M.", 200),
    ]);
    let airings = play_on(&pool, 20, 0);
    assert!(
        airings
            .windows(2)
            .all(|pair| pair[0].track.title != pair[1].track.title)
    );
}

#[test]
fn limits_shrink_to_fit_a_small_pool() {
    let limits = RepeatLimits::for_pool(&Spacing::default(), &pool_of(10, 5));
    assert_eq!(limits.song, Duration::from_secs(1000));
    assert_eq!(limits.artist, Duration::from_secs(500));
    assert!(limits.are_shorter_than(&Spacing::default()));
}

#[test]
fn a_single_artist_has_no_artist_limit() {
    let limits = RepeatLimits::for_pool(&Spacing::default(), &pool_of(10, 1));
    assert_eq!(limits.artist, Duration::ZERO);
}
