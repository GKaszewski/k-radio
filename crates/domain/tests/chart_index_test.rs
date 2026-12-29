use domain::chart::{ChartEntry, ChartIndex};
use domain::testing::track;

fn index() -> ChartIndex {
    let entry = |title: &str, artist: &str, peak| ChartEntry {
        title: title.into(),
        artist: artist.into(),
        peak,
    };
    ChartIndex::new(vec![
        entry("Crazy In Love", "Beyonce Featuring Jay-Z", 7),
        entry("Crazy In Love", "Beyonce Featuring Jay-Z", 1),
        entry("Losing My Religion", "R.E.M.", 4),
        entry("Closer", "The Chainsmokers Featuring Halsey", 1),
    ])
}

fn peak(title: &str, artist: &str) -> Option<u8> {
    let mut song = track("1", artist, 200);
    song.title = title.into();
    index().peak_of(&song)
}

#[test]
fn spelling_differences_still_match_and_the_best_peak_wins() {
    assert_eq!(peak("Crazy in Love (feat. JAY-Z)", "Beyoncé"), Some(1));
    assert_eq!(peak("Losing My Religion", "REM"), Some(4));
    assert_eq!(peak("Closer", "Chainsmokers & Halsey"), Some(1));
}

#[test]
fn other_songs_do_not_match() {
    assert_eq!(peak("Closer", "Ne-Yo"), None);
    assert_eq!(peak("Everybody Hurts", "R.E.M."), None);
}
