use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};

use domain::listening::HeardMeter;

const SONG: Duration = Duration::from_secs(200);

fn at(seconds: i64) -> DateTime<Utc> {
    "2026-12-29T12:00:00Z".parse::<DateTime<Utc>>().unwrap() + TimeDelta::seconds(seconds)
}

#[test]
fn half_a_song_counts_from_when_listening_began() {
    let mut meter = HeardMeter::default();
    meter.device_joined(at(10));
    assert_eq!(meter.take_play(SONG, at(109)), None);
    assert_eq!(meter.take_play(SONG, at(110)), Some(at(10)));
}

#[test]
fn one_song_counts_once() {
    let mut meter = HeardMeter::default();
    meter.device_joined(at(0));
    assert!(meter.take_play(SONG, at(150)).is_some());
    assert!(meter.take_play(SONG, at(200)).is_none());
}

#[test]
fn overlapping_devices_do_not_add_up() {
    let mut meter = HeardMeter::default();
    meter.device_joined(at(0));
    meter.device_joined(at(0));
    meter.device_left(at(60));
    assert!(meter.take_play(SONG, at(99)).is_none());
    assert!(meter.take_play(SONG, at(100)).is_some());
}

#[test]
fn separate_visits_add_up_and_gaps_do_not() {
    let mut meter = HeardMeter::default();
    meter.device_joined(at(0));
    meter.device_left(at(50));
    meter.device_joined(at(120));
    assert!(meter.take_play(SONG, at(169)).is_none());
    assert_eq!(meter.take_play(SONG, at(170)), Some(at(0)));
}

#[test]
fn four_minutes_are_always_enough() {
    let mut meter = HeardMeter::default();
    meter.device_joined(at(0));
    let long_song = Duration::from_secs(3000);
    assert!(meter.take_play(long_song, at(239)).is_none());
    assert!(meter.take_play(long_song, at(240)).is_some());
}

#[test]
fn very_short_songs_never_count() {
    let mut meter = HeardMeter::default();
    meter.device_joined(at(0));
    assert!(meter.take_play(Duration::from_secs(29), at(29)).is_none());
}

#[test]
fn a_new_song_starts_from_zero() {
    let mut meter = HeardMeter::default();
    meter.device_joined(at(0));
    meter.take_play(SONG, at(200));
    meter.song_changed(at(200));
    assert!(meter.take_play(SONG, at(299)).is_none());
    assert_eq!(meter.take_play(SONG, at(300)), Some(at(200)));
}

#[test]
fn nobody_listening_counts_nothing() {
    let mut meter = HeardMeter::default();
    meter.song_changed(at(0));
    assert!(meter.take_play(SONG, at(200)).is_none());
}
