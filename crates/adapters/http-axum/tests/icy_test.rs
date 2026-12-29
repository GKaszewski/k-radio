use bytes::Bytes;

use http_axum::IcyWeaver;

fn unweave(mut woven: &[u8], every: usize) -> (Vec<u8>, Vec<String>) {
    let (mut audio, mut titles) = (Vec::new(), Vec::new());
    while woven.len() > every {
        audio.extend(&woven[..every]);
        let length = usize::from(woven[every]) * 16;
        let block = &woven[every + 1..every + 1 + length];
        if length > 0 {
            let text = String::from_utf8(block.to_vec()).unwrap();
            titles.push(text.trim_end_matches('\0').to_string());
        }
        woven = &woven[every + 1 + length..];
    }
    audio.extend(woven);
    (audio, titles)
}

#[test]
fn puts_a_title_after_every_interval_and_repeats_nothing() {
    let woven = IcyWeaver::new(4).weave(Bytes::from_static(b"abcdefgh"), "A - B");
    let mut expected = b"abcd\x02StreamTitle='A - B';".to_vec();
    expected.resize(4 + 1 + 32, 0);
    expected.extend(b"efgh\x00");
    assert_eq!(woven, expected);
}

#[test]
fn how_the_audio_is_split_does_not_matter() {
    let audio: Vec<u8> = (0..=255).cycle().take(1000).collect();
    let whole = IcyWeaver::new(64).weave(Bytes::from(audio.clone()), "T");
    let mut weaver = IcyWeaver::new(64);
    let pieces: Vec<u8> = audio
        .iter()
        .flat_map(|byte| weaver.weave(Bytes::copy_from_slice(&[*byte]), "T"))
        .collect();
    assert_eq!(whole, pieces);
}

#[test]
fn awkward_titles_keep_the_audio_intact() {
    let audio: Vec<u8> = (0..=255).cycle().take(1000).collect();
    for title in [
        "Don't Speak",
        "Zażółć gęślą jaźń",
        "x';y",
        "",
        &"ż".repeat(10_000),
    ] {
        let woven = IcyWeaver::new(100).weave(Bytes::from(audio.clone()), title);
        let (heard, titles) = unweave(&woven, 100);
        assert_eq!(heard, audio, "{title}");
        assert_eq!(titles.len(), 1);
        assert!(titles[0].starts_with("StreamTitle='") && titles[0].ends_with("';"));
        assert_eq!(titles[0].matches("';").count(), 1);
    }
}
