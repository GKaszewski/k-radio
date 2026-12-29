mod support;

use std::sync::atomic::Ordering;
use std::time::Duration;

use domain::listening::LinkKind::{Private, Share};
use domain::station::{Source, StationRules};
use domain::testing::FakeLibrary;

use support::{FakeEngine, draft, hear, song, world, world_with};

const SECOND: Duration = Duration::from_secs(1);
const SILENCE: u8 = 0;

#[tokio::test(start_paused = true)]
async fn nothing_runs_without_listeners() {
    let world = world(vec![song(1, 200)]);
    let station = world.station().await;
    assert!(world.broadcaster.on_air(&station).await.unwrap().is_some());
    assert!(!world.broadcaster.is_live(&station.id).await);
    assert_eq!(world.engine.encoders.load(Ordering::SeqCst), 0);
    assert!(world.music.fetched.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn songs_follow_each_other_without_a_gap() {
    let world = world(vec![song(1, 20), song(2, 20), song(3, 20)]);
    let station = world.station().await;
    let mut listener = world
        .broadcaster
        .join(&station, Private)
        .await
        .unwrap()
        .unwrap();
    let mut heard = hear(&mut listener, 90 * SECOND).await;
    assert!(heard.len() >= 900, "{}", heard.len());
    assert!(!heard.contains(&SILENCE));
    heard.dedup();
    assert!(heard.len() >= 5, "{heard:?}");
}

#[tokio::test(start_paused = true)]
async fn two_listeners_share_one_encoder_and_the_second_starts_at_once() {
    let world = world(vec![song(1, 200)]);
    let station = world.station().await;
    let mut first = world
        .broadcaster
        .join(&station, Private)
        .await
        .unwrap()
        .unwrap();
    hear(&mut first, 10 * SECOND).await;
    let mut second = world
        .broadcaster
        .join(&station, Share)
        .await
        .unwrap()
        .unwrap();
    assert!(!hear(&mut second, Duration::from_millis(1)).await.is_empty());
    assert_eq!(world.engine.encoders.load(Ordering::SeqCst), 1);
    assert_eq!(first.on_air(), second.on_air());
}

#[tokio::test(start_paused = true)]
async fn stops_thirty_seconds_after_the_last_listener_and_cleans_up() {
    let world = world(vec![song(1, 200)]);
    let station = world.station().await;
    let mut listener = world
        .broadcaster
        .join(&station, Private)
        .await
        .unwrap()
        .unwrap();
    hear(&mut listener, 5 * SECOND).await;
    drop(listener);
    tokio::time::sleep(29 * SECOND).await;
    assert!(world.broadcaster.is_live(&station.id).await);
    tokio::time::sleep(3 * SECOND).await;
    assert!(!world.broadcaster.is_live(&station.id).await);
    tokio::time::sleep(SECOND).await;
    assert_eq!(std::fs::read_dir(world.folder.path()).unwrap().count(), 0);
}

#[tokio::test(start_paused = true)]
async fn coming_back_in_time_continues_the_same_broadcast() {
    let world = world(vec![song(1, 200)]);
    let station = world.station().await;
    drop(world.broadcaster.join(&station, Private).await.unwrap());
    tokio::time::sleep(20 * SECOND).await;
    let mut listener = world
        .broadcaster
        .join(&station, Private)
        .await
        .unwrap()
        .unwrap();
    assert!(hear(&mut listener, 40 * SECOND).await.len() > 350);
    assert_eq!(world.engine.encoders.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn joining_around_the_moment_it_stops_still_gives_audio() {
    for tenths in 295..=310 {
        let world = world(vec![song(1, 200)]);
        let station = world.station().await;
        drop(world.broadcaster.join(&station, Private).await.unwrap());
        tokio::time::sleep(Duration::from_millis(tenths * 100)).await;
        let mut listener = world
            .broadcaster
            .join(&station, Private)
            .await
            .unwrap()
            .unwrap();
        assert!(
            hear(&mut listener, 35 * SECOND).await.len() > 300,
            "{tenths}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn a_broken_song_is_skipped() {
    let world = world(vec![song(1, 30), song(2, 30), song(3, 30)]);
    let broken = song(1, 30).id;
    world.music.broken_songs.lock().unwrap().insert(broken);
    let station = world.station().await;
    let mut listener = world
        .broadcaster
        .join(&station, Private)
        .await
        .unwrap()
        .unwrap();
    let heard = hear(&mut listener, 100 * SECOND).await;
    assert!(heard.contains(&2) && heard.contains(&3) && !heard.contains(&1));
}

#[tokio::test(start_paused = true)]
async fn songs_without_audio_do_not_spin() {
    let engine = FakeEngine {
        songs_are_empty: true,
        ..Default::default()
    };
    let world = world_with(
        vec![song(1, 30), song(2, 30)],
        engine,
        FakeLibrary::default(),
    );
    let station = world.station().await;
    let mut listener = world
        .broadcaster
        .join(&station, Private)
        .await
        .unwrap()
        .unwrap();
    let heard = hear(&mut listener, 60 * SECOND).await;
    assert!(heard.iter().all(|marker| *marker == SILENCE));
    assert!(world.music.fetched.lock().unwrap().len() < 20);
}

#[tokio::test(start_paused = true)]
async fn an_outage_gives_silence_and_then_recovers() {
    let world = world(vec![song(1, 30), song(2, 30)]);
    let station = world.station().await;
    *world.music.is_down.lock().unwrap() = true;
    let mut listener = world
        .broadcaster
        .join(&station, Private)
        .await
        .unwrap()
        .unwrap();
    let silent = hear(&mut listener, 60 * SECOND).await;
    assert!(silent.len() > 500 && silent.iter().all(|marker| *marker == SILENCE));
    *world.music.is_down.lock().unwrap() = false;
    let heard = hear(&mut listener, 90 * SECOND).await;
    assert!(heard.iter().any(|marker| *marker != SILENCE));
}

#[tokio::test(start_paused = true)]
async fn hearing_a_song_on_two_devices_counts_once() {
    let world = world(vec![song(1, 200), song(2, 200)]);
    let station = world.station().await;
    let mut phone = world
        .broadcaster
        .join(&station, Private)
        .await
        .unwrap()
        .unwrap();
    let _tv = world
        .broadcaster
        .join(&station, Private)
        .await
        .unwrap()
        .unwrap();
    let _friend = world
        .broadcaster
        .join(&station, Share)
        .await
        .unwrap()
        .unwrap();
    hear(&mut phone, 150 * SECOND).await;
    assert_eq!(world.store.plays.lock().unwrap().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn the_share_link_counts_for_nobody() {
    let world = world(vec![song(1, 200)]);
    let station = world.station().await;
    let mut friend = world
        .broadcaster
        .join(&station, Share)
        .await
        .unwrap()
        .unwrap();
    hear(&mut friend, 400 * SECOND).await;
    assert!(world.store.plays.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn plays_can_be_switched_off() {
    let world = world(vec![song(1, 200)]);
    let station = world.station().await;
    for connection in world.store.connections.lock().unwrap().values_mut() {
        connection.counts_plays = false;
    }
    let mut listener = world
        .broadcaster
        .join(&station, Private)
        .await
        .unwrap()
        .unwrap();
    hear(&mut listener, 400 * SECOND).await;
    assert!(world.store.plays.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn new_rules_apply_after_the_current_song() {
    let world = world(vec![song(1, 60), song(2, 60)]);
    let station = world.station().await;
    let mut listener = world
        .broadcaster
        .join(&station, Private)
        .await
        .unwrap()
        .unwrap();
    let playing = hear(&mut listener, 5 * SECOND).await[0];
    let only = StationRules {
        play_from: vec![Source::Artist(format!("Artist {playing}"))],
        ..Default::default()
    };
    world
        .service
        .update(&world.user, &station.id, draft(only))
        .await
        .unwrap();
    let mut heard = hear(&mut listener, 200 * SECOND).await;
    heard.dedup();
    assert_eq!(heard, [playing]);
}

#[tokio::test(start_paused = true)]
async fn a_replaced_link_disconnects_only_its_own_listeners() {
    let world = world(vec![song(1, 200)]);
    let station = world.station().await;
    let mut mine = world
        .broadcaster
        .join(&station, Private)
        .await
        .unwrap()
        .unwrap();
    let mut friend = world
        .broadcaster
        .join(&station, Share)
        .await
        .unwrap()
        .unwrap();
    hear(&mut mine, SECOND).await;
    let link = world
        .service
        .replace_link(&world.user, &station.id, Share)
        .await
        .unwrap();
    assert!(friend.next().await.is_none());
    assert!(!hear(&mut mine, 5 * SECOND).await.is_empty());
    assert_eq!(link, "http://radio.test/listen/secret2.mp3");
}

#[tokio::test(start_paused = true)]
async fn an_emptied_station_finishes_its_song_and_goes_off_air() {
    let world = world(vec![song(1, 30)]);
    let station = world.station().await;
    let mut listener = world
        .broadcaster
        .join(&station, Private)
        .await
        .unwrap()
        .unwrap();
    world.store.tracks.lock().unwrap().clear();
    world.broadcaster.rules_changed(&station.id).await;
    let heard = hear(&mut listener, 100 * SECOND).await;
    assert!(heard.len() >= 290 && heard.len() <= 300, "{}", heard.len());
    tokio::time::sleep(5 * SECOND).await;
    assert!(
        world
            .broadcaster
            .join(&station, Private)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test(start_paused = true)]
async fn loudness_is_measured_once_per_song() {
    let world = world(vec![song(1, 20), song(2, 20)]);
    let station = world.station().await;
    let mut listener = world
        .broadcaster
        .join(&station, Private)
        .await
        .unwrap()
        .unwrap();
    hear(&mut listener, 200 * SECOND).await;
    assert_eq!(world.engine.measured.load(Ordering::SeqCst), 2);
}
