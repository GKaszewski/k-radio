use domain::chart::{ChartEntry, ChartIndex, ChartMonth, ChartPeriod};
use domain::testing::track;

fn month(text: &str) -> ChartMonth {
    ChartMonth::parse(text).unwrap()
}

fn index() -> ChartIndex {
    let entry = |title: &str, artist: &str, best: &[(&str, u8)]| ChartEntry {
        title: title.into(),
        artist: artist.into(),
        best_by_month: best.iter().map(|(at, best)| (month(at), *best)).collect(),
    };
    ChartIndex::new(vec![
        entry(
            "Crazy In Love",
            "Beyonce Featuring Jay-Z",
            &[("2003-06", 7)],
        ),
        entry(
            "Crazy In Love",
            "Beyonce Featuring Jay-Z",
            &[("2003-07", 1)],
        ),
        entry(
            "Losing My Religion",
            "R.E.M.",
            &[("1991-03", 60), ("1991-06", 4), ("1991-08", 30)],
        ),
        entry(
            "Closer",
            "The Chainsmokers Featuring Halsey",
            &[("2016-09", 1)],
        ),
    ])
}

fn best(title: &str, artist: &str, from: Option<&str>, to: Option<&str>) -> Option<u8> {
    let mut song = track("1", artist, 200);
    song.title = title.into();
    let period = ChartPeriod::new(from.map(month), to.map(month)).unwrap();
    index().best_position(&song, &period)
}

#[test]
fn spelling_differences_still_match_and_the_best_position_wins() {
    let ever = |title, artist| best(title, artist, None, None);
    assert_eq!(ever("Crazy in Love (feat. JAY-Z)", "Beyoncé"), Some(1));
    assert_eq!(ever("Losing My Religion", "REM"), Some(4));
    assert_eq!(ever("Closer", "Chainsmokers & Halsey"), Some(1));
}

#[test]
fn other_songs_do_not_match() {
    assert_eq!(best("Closer", "Ne-Yo", None, None), None);
    assert_eq!(best("Everybody Hurts", "R.E.M.", None, None), None);
}

#[test]
fn a_period_looks_only_at_its_own_months() {
    let during = |from, to| best("Losing My Religion", "R.E.M.", from, to);
    assert_eq!(during(Some("1991-07"), Some("1991-08")), Some(30));
    assert_eq!(during(None, Some("1991-03")), Some(60));
    assert_eq!(during(Some("1991-06"), None), Some(4));
    assert_eq!(during(Some("1998-06"), Some("1998-08")), None);
}

#[test]
fn impossible_months_and_backwards_periods_are_refused() {
    for text in ["1998", "1998-13", "1998-00", "June", ""] {
        assert!(ChartMonth::parse(text).is_err(), "{text}");
    }
    assert!(ChartPeriod::new(Some(month("1999-01")), Some(month("1998-12"))).is_err());
}
