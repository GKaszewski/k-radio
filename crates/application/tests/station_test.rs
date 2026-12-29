mod support;

use std::collections::HashSet;
use std::time::Duration;

use application::library::use_cases::disconnect;
use domain::chart::{ChartMonth, ChartPeriod};
use domain::errors::DomainError;
use domain::library::PlaylistId;
use domain::listening::{LinkKind, Play};
use domain::station::{ChartRule, Source, StationRules, YearRange};
use domain::testing::FakeLibrary;
use domain::user::UserId;

use support::{FakeEngine, draft, hear, song, world, world_with};

const HOUR: Duration = Duration::from_secs(3600);

#[tokio::test]
async fn a_station_needs_at_least_one_song() {
    let world = world(vec![song(1, 200)]);
    let rules = StationRules {
        years: Some(YearRange::new(1970, 1971).unwrap()),
        ..Default::default()
    };
    let error = world
        .service
        .create(&world.user, draft(rules))
        .await
        .unwrap_err();
    assert!(matches!(error, DomainError::InvalidInput(_)));
    assert!(world.store.stations.lock().unwrap().is_empty());
}

#[tokio::test]
async fn other_people_cannot_reach_my_station() {
    let world = world(vec![song(1, 200)]);
    let station = world.station().await;
    let stranger = UserId::generate();
    assert!(world.service.find(&stranger, &station.id).await.is_err());
    assert!(world.service.delete(&stranger, &station.id).await.is_err());
    let link = world
        .service
        .link_url(&stranger, &station.id, LinkKind::Share)
        .await;
    assert!(matches!(link, Err(DomainError::NotFound(_))));
    assert!(world.service.owned_by(&stranger).await.unwrap().is_empty());
}

#[tokio::test]
async fn both_links_play_and_unknown_ones_do_not() {
    let world = world(vec![song(1, 200)]);
    world.station().await;
    assert!(world.service.listen("secret0").await.unwrap().1.is_some());
    assert!(world.service.listen("secret1").await.unwrap().1.is_some());
    assert!(matches!(
        world.service.listen("guess").await,
        Err(DomainError::NotFound(_))
    ));
}

#[tokio::test]
async fn an_old_link_stops_working() {
    let world = world(vec![song(1, 200)]);
    let station = world.station().await;
    world
        .service
        .replace_link(&world.user, &station.id, LinkKind::Private)
        .await
        .unwrap();
    assert!(world.service.listen("secret0").await.is_err());
    assert!(world.service.listen("secret2").await.is_ok());
}

#[tokio::test]
async fn listed_stations_follow_every_change() {
    let world = world(vec![song(1, 200)]);
    let station = world.station().await;
    let listed = || {
        world
            .music
            .listed
            .lock()
            .unwrap()
            .values()
            .cloned()
            .collect::<Vec<_>>()
    };
    assert!(listed().is_empty());

    world
        .service
        .list_in_directory(&world.user, true)
        .await
        .unwrap();
    assert_eq!(
        listed(),
        [("90s".into(), "http://radio.test/listen/secret0.mp3".into())]
    );
    world
        .service
        .replace_link(&world.user, &station.id, LinkKind::Private)
        .await
        .unwrap();
    assert_eq!(listed()[0].1, "http://radio.test/listen/secret2.mp3");
    world
        .service
        .list_in_directory(&world.user, false)
        .await
        .unwrap();
    assert!(listed().is_empty());

    world
        .service
        .list_in_directory(&world.user, true)
        .await
        .unwrap();
    world
        .service
        .delete(&world.user, &station.id)
        .await
        .unwrap();
    assert!(listed().is_empty());
}

#[tokio::test]
async fn only_an_admin_can_list_stations() {
    let music = FakeLibrary {
        refuses_directory: true,
        ..Default::default()
    };
    let world = world_with(vec![song(1, 200)], FakeEngine::default(), music);
    let refused = world.service.list_in_directory(&world.user, true).await;
    assert!(matches!(refused, Err(DomainError::Forbidden(_))));
    assert!(
        !world
            .library
            .connection(&world.user)
            .await
            .unwrap()
            .publishes_stations
    );
}

#[tokio::test(start_paused = true)]
async fn playlists_are_reread_after_fifteen_minutes_and_survive_an_outage() {
    let world = world(vec![song(1, 200), song(2, 200)]);
    let mine = PlaylistId::new("mine");
    let fill = |songs: &[domain::track::TrackId]| {
        let songs: HashSet<_> = songs.iter().cloned().collect();
        world
            .music
            .playlists
            .lock()
            .unwrap()
            .insert(mine.clone(), songs);
    };
    let rules = StationRules {
        play_from: vec![Source::Playlist(mine.clone())],
        ..Default::default()
    };
    let size = async || {
        world
            .library
            .pool(&world.user, &rules)
            .await
            .unwrap()
            .tracks()
            .len()
    };

    fill(&[song(1, 200).id]);
    assert_eq!(size().await, 1);
    fill(&[song(1, 200).id, song(2, 200).id]);
    assert_eq!(size().await, 1);
    tokio::time::advance(HOUR / 4).await;
    assert_eq!(size().await, 2);
    *world.music.is_down.lock().unwrap() = true;
    tokio::time::advance(HOUR).await;
    assert_eq!(size().await, 2);
}

#[tokio::test]
async fn a_chart_station_keeps_only_hits() {
    let world = world(vec![song(1, 200), song(2, 200)]);
    let rules = StationRules {
        chart: Some(ChartRule::new(10).unwrap()),
        ..Default::default()
    };
    let preview = world.service.preview(&world.user, &rules).await.unwrap();
    assert_eq!(preview.pool.tracks(), [song(1, 200)]);
}

#[tokio::test]
async fn a_time_travel_station_keeps_only_hits_of_its_months() {
    let world = world(vec![song(1, 200), song(2, 200)]);
    let hits_of = async |year| {
        let month = |month| Some(ChartMonth::new(year, month).unwrap());
        let summer = ChartPeriod::new(month(6), month(8)).unwrap();
        let rules = StationRules {
            chart: Some(ChartRule::new(10).unwrap().during(summer)),
            ..Default::default()
        };
        let preview = world.service.preview(&world.user, &rules).await.unwrap();
        preview.pool.tracks().len()
    };
    assert_eq!((hits_of(1998).await, hits_of(1999).await), (1, 0));
}

#[tokio::test(start_paused = true)]
async fn disconnecting_silences_every_station_but_keeps_them() {
    let world = world(vec![song(1, 200)]);
    let station = world.station().await;
    let mut listener = world
        .broadcaster
        .join(&station, LinkKind::Private)
        .await
        .unwrap()
        .unwrap();
    let deps = disconnect::Deps {
        connections: world.store.clone(),
        stations: world.store.clone(),
        directory: world.directory.clone(),
        broadcaster: world.broadcaster.clone(),
    };
    disconnect::execute(&world.user, &deps).await.unwrap();

    assert!(listener.next().await.is_none());
    assert!(world.library.connection(&world.user).await.is_err());
    assert_eq!(world.service.owned_by(&world.user).await.unwrap().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn history_shows_the_newest_song_first_and_nothing_from_the_future() {
    let world = world((1..=4).map(|marker| song(marker, 100)).collect());
    let station = world.station().await;
    let mut listener = world
        .broadcaster
        .join(&station, LinkKind::Private)
        .await
        .unwrap()
        .unwrap();
    hear(&mut listener, Duration::from_secs(250)).await;

    let history = world.broadcaster.recently_aired(&station).await.unwrap();
    let on_air = world.broadcaster.on_air(&station).await.unwrap().unwrap();
    assert!(history.len() >= 3);
    assert_eq!(history[0], on_air);
    assert!(history.is_sorted_by(|newer, older| newer.starts_at > older.starts_at));
}

#[tokio::test(start_paused = true)]
async fn an_outage_delays_plays_but_does_not_lose_them() {
    let world = world(vec![song(1, 200)]);
    let heard_at = "2026-12-29T11:00:00Z".parse().unwrap();
    let play = Play::new(world.user.clone(), song(1, 200).id, heard_at);
    domain::ports::PlayQueuePort::add(world.store.as_ref(), &play)
        .await
        .unwrap();

    *world.music.is_down.lock().unwrap() = true;
    world.reporter.report_due().await.unwrap();
    *world.music.is_down.lock().unwrap() = false;
    world.reporter.report_due().await.unwrap();
    assert!(world.music.plays.lock().unwrap().is_empty());

    tokio::time::advance(HOUR).await;
    world.reporter.report_due().await.unwrap();
    world.reporter.report_due().await.unwrap();
    assert_eq!(
        *world.music.plays.lock().unwrap(),
        [(song(1, 200).id, heard_at)]
    );
}
