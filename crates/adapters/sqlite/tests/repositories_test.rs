use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::SqlitePool;

use domain::chart::{ChartMonth, ChartPeriod};
use domain::errors::DomainError;
use domain::library::{EncryptedCredential, LibraryAddress, LibraryConnection, PlaylistId};
use domain::listening::{LinkDigest, LinkKind, ListeningLink, Play, StationListLink};
use domain::ports::*;
use domain::station::*;
use domain::testing::track;
use domain::timeline::Airing;
use domain::track::{Gain, Genre, TrackId};
use domain::user::{Email, PasswordHash, User, UserId, Username};
use sqlite::repositories::*;

async fn database() -> (tempfile::TempDir, SqlitePool) {
    let folder = tempfile::tempdir().unwrap();
    let url = format!("sqlite://{}/test.db", folder.path().display());
    let pool = sqlite::create_pool(&url).await.unwrap();
    sqlite::run_migrations(&pool).await.unwrap();
    sqlite::run_migrations(&pool).await.unwrap();
    (folder, pool)
}

fn user(name: &str) -> User {
    User::new(
        Username::new(name).unwrap(),
        Email::new(format!("{name}@example.com")).unwrap(),
        PasswordHash::new("hash".to_string()),
    )
}

async fn connected_user(pool: &SqlitePool) -> UserId {
    let user = user("gabriel");
    SqliteUserCommandRepository::new(pool.clone())
        .save(&user)
        .await
        .unwrap();
    let connection = LibraryConnection::new(
        user.id().clone(),
        LibraryAddress::new("https://music.example.com").unwrap(),
        "me".into(),
        EncryptedCredential::from_persistence(vec![1, 2, 3]),
    );
    let library = SqliteLibraryRepository::new(pool.clone());
    LibraryConnectionCommandPort::save(&library, &connection)
        .await
        .unwrap();
    user.id().clone()
}

fn summer_of_1998() -> ChartPeriod {
    let month = |text| Some(ChartMonth::parse(text).unwrap());
    ChartPeriod::new(month("1998-06"), month("1998-08")).unwrap()
}

fn station(owner: &UserId) -> Station {
    let rules = StationRules {
        play_from: vec![
            Source::Artist("R.E.M.".into()),
            Source::Playlist(PlaylistId::new("p1")),
        ],
        years: Some(YearRange::new(1990, 1999).unwrap()),
        genres: vec![Genre::new("Rock")],
        never_play: vec![
            Exclusion::Genre(Genre::new("Score")),
            Exclusion::Artist("Someone".into()),
            Exclusion::Playlist(PlaylistId::new("p2")),
        ],
        spacing: Spacing::new(Duration::from_secs(60), Duration::from_secs(7200)).unwrap(),
        chart: Some(ChartRule::new(40).unwrap().during(summer_of_1998())),
    };
    Station::new(
        owner.clone(),
        StationName::new("90s ✨").unwrap(),
        StationColour::Teal,
        rules,
    )
}

fn now() -> DateTime<Utc> {
    "2026-12-29T12:00:00.123Z".parse().unwrap()
}

#[tokio::test]
async fn only_the_first_account_can_use_the_closed_door() {
    let (_folder, pool) = database().await;
    let (commands, queries) = (
        SqliteUserCommandRepository::new(pool.clone()),
        SqliteUserQueryRepository::new(pool.clone()),
    );
    assert!(!queries.any_exist().await.unwrap());
    commands.save_first(&user("first")).await.unwrap();
    let refused = commands.save_first(&user("second")).await;
    assert!(matches!(refused, Err(DomainError::Forbidden(_))));
    assert!(queries.any_exist().await.unwrap());
}

#[tokio::test]
async fn a_station_keeps_all_its_rules() {
    let (_folder, pool) = database().await;
    let owner = connected_user(&pool).await;
    let repository = SqliteStationRepository::new(pool);
    let station = station(&owner);
    repository.save(&station).await.unwrap();
    let loaded = repository.find(&station.id).await.unwrap().unwrap();
    assert_eq!(
        (loaded.name, loaded.colour),
        (station.name.clone(), station.colour)
    );
    assert_eq!(loaded.rules, station.rules);
    assert_eq!(repository.owned_by(&owner).await.unwrap().len(), 1);
    assert!(
        repository
            .owned_by(&UserId::generate())
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn saving_a_station_again_keeps_its_directory_entry_and_links() {
    let (_folder, pool) = database().await;
    let owner = connected_user(&pool).await;
    let repository = SqliteStationRepository::new(pool.clone());
    let links = SqliteListeningLinkRepository::new(pool);
    let station = station(&owner);
    repository.save(&station).await.unwrap();
    let entry = DirectoryEntryId("r1".into());
    repository
        .remember_directory_entry(&station.id, Some(&entry))
        .await
        .unwrap();
    links.save(&link(&station.id, "one")).await.unwrap();
    repository.save(&station).await.unwrap();
    assert_eq!(
        repository.directory_entry(&station.id).await.unwrap(),
        Some(entry)
    );
    assert!(
        links
            .find(&station.id, LinkKind::Private)
            .await
            .unwrap()
            .is_some()
    );
}

fn link(station_id: &StationId, digest: &str) -> ListeningLink {
    ListeningLink {
        station_id: station_id.clone(),
        kind: LinkKind::Private,
        digest: LinkDigest::new(digest),
        sealed_secret: EncryptedCredential::from_persistence(vec![9]),
    }
}

#[tokio::test]
async fn a_replaced_link_is_no_longer_found() {
    let (_folder, pool) = database().await;
    let station = station(&connected_user(&pool).await);
    SqliteStationRepository::new(pool.clone())
        .save(&station)
        .await
        .unwrap();
    let links = SqliteListeningLinkRepository::new(pool);
    links.save(&link(&station.id, "old")).await.unwrap();
    links.save(&link(&station.id, "new")).await.unwrap();
    assert!(
        links
            .find_by_digest(&LinkDigest::new("old"))
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        links
            .find_by_digest(&LinkDigest::new("new"))
            .await
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn deleting_a_station_deletes_everything_about_it() {
    let (_folder, pool) = database().await;
    let station = station(&connected_user(&pool).await);
    let stations = SqliteStationRepository::new(pool.clone());
    let links = SqliteListeningLinkRepository::new(pool.clone());
    let airings = SqliteAiringLog::new(pool);
    stations.save(&station).await.unwrap();
    links.save(&link(&station.id, "one")).await.unwrap();
    let airing = Airing {
        track: track("a", "R.E.M.", 200),
        starts_at: now(),
    };
    airings.append(&station.id, &airing).await.unwrap();
    stations.delete(&station.id).await.unwrap();
    assert!(
        links
            .find_by_digest(&LinkDigest::new("one"))
            .await
            .unwrap()
            .is_none()
    );
    assert!(airings.since(&station.id, now()).await.unwrap().is_empty());
}

#[tokio::test]
async fn airings_come_back_in_order_and_old_ones_are_pruned() {
    let (_folder, pool) = database().await;
    let station = station(&connected_user(&pool).await);
    SqliteStationRepository::new(pool.clone())
        .save(&station)
        .await
        .unwrap();
    let log = SqliteAiringLog::new(pool);
    let airing = |hours| Airing {
        track: track("a", "R.E.M.", 200),
        starts_at: now() - TimeDelta::hours(hours),
    };
    for hours in [1, 3, 2] {
        log.append(&station.id, &airing(hours)).await.unwrap();
    }
    let since = now() - TimeDelta::hours(2);
    assert_eq!(
        log.since(&station.id, since).await.unwrap(),
        [airing(2), airing(1)]
    );
    log.delete_before(since).await.unwrap();
    let everything = now() - TimeDelta::days(9);
    assert_eq!(log.since(&station.id, everything).await.unwrap().len(), 2);
}

#[tokio::test]
async fn the_song_list_is_replaced_and_leaves_with_its_connection() {
    let (_folder, pool) = database().await;
    let owner = connected_user(&pool).await;
    let library = SqliteLibraryRepository::new(pool);
    let mut detailed = track("a", "Beyoncé", 200);
    detailed.gain = Some(Gain::new(-7.5));
    detailed.genres = vec![Genre::new("R&B")];
    assert!(library.refreshed_at(&owner).await.unwrap().is_none());
    library
        .replace(&owner, &[track("old", "X", 10)])
        .await
        .unwrap();
    library
        .replace(&owner, std::slice::from_ref(&detailed))
        .await
        .unwrap();
    assert_eq!(library.tracks(&owner).await.unwrap(), [detailed]);
    assert!(library.refreshed_at(&owner).await.unwrap().is_some());

    let id = TrackId::new("a");
    MeasuredGainPort::save(&library, &owner, &id, Gain::new(-3.0))
        .await
        .unwrap();
    let gain = MeasuredGainPort::find(&library, &owner, &id).await.unwrap();
    assert_eq!(gain, Some(Gain::new(-3.0)));

    library.delete(&owner).await.unwrap();
    assert!(library.tracks(&owner).await.unwrap().is_empty());
}

#[tokio::test]
async fn postponed_plays_wait_for_their_time() {
    let (_folder, pool) = database().await;
    let owner = connected_user(&pool).await;
    let queue = SqlitePlayQueue::new(pool);
    let play = Play::new(owner, TrackId::new("a"), now());
    queue.add(&play).await.unwrap();
    queue
        .postpone(&play.id, now() + TimeDelta::minutes(5))
        .await
        .unwrap();
    assert!(queue.due(now()).await.unwrap().is_empty());
    let due = queue.due(now() + TimeDelta::minutes(5)).await.unwrap();
    assert_eq!((due[0].attempts, due[0].heard_at), (1, now()));
    queue.remove(&play.id).await.unwrap();
    assert!(
        queue
            .due(now() + TimeDelta::days(1))
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn rules_saved_before_chart_periods_existed_still_load() {
    let (_folder, pool) = database().await;
    let owner = connected_user(&pool).await;
    let stations = SqliteStationRepository::new(pool.clone());
    let mut station = station(&owner);
    StationCommandPort::save(&stations, &station).await.unwrap();
    sqlx::query("UPDATE stations SET rules = json_remove(rules, '$.chart_from', '$.chart_to')")
        .execute(&pool)
        .await
        .unwrap();
    station.rules.chart = Some(ChartRule::new(40).unwrap());
    let loaded = StationQueryPort::find(&stations, &station.id)
        .await
        .unwrap();
    assert_eq!(loaded.unwrap().rules, station.rules);
}

#[tokio::test]
async fn an_account_has_one_station_list_link() {
    let (_folder, pool) = database().await;
    let owner = connected_user(&pool).await;
    let links = SqliteStationListLinkRepository::new(pool);
    assert!(links.find(&owner).await.unwrap().is_none());

    for digest in ["old", "new"] {
        let link = StationListLink {
            owner: owner.clone(),
            digest: LinkDigest::new(digest),
            sealed_secret: EncryptedCredential::from_persistence(vec![1, 2, 3]),
        };
        links.save(&link).await.unwrap();
    }
    let old = links.find_by_digest(&LinkDigest::new("old")).await.unwrap();
    assert!(old.is_none());
    let new = links.find_by_digest(&LinkDigest::new("new")).await.unwrap();
    assert_eq!(new.unwrap().owner, owner);
    let kept = links.find(&owner).await.unwrap().unwrap();
    assert_eq!(kept.sealed_secret.value(), [1, 2, 3]);
}
