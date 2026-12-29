mod support;

use std::sync::Arc;

use application::station::StationList;
use domain::errors::DomainError;
use domain::testing::{FakeCipher, FakeLinkSecrets};
use domain::user::UserId;
use support::*;

#[tokio::test]
async fn the_list_holds_my_stations_with_their_private_links() {
    let world = world(vec![song(1, 200)]);
    world.station().await;
    let user = world.user.clone();
    let list = list_of(world);
    assert!(list.url(&user).await.unwrap().is_none());

    let url = list.replace_link(&user).await.unwrap();
    assert_eq!(list.url(&user).await.unwrap(), Some(url.clone()));
    let listed = list.open(secret_in(&url)).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].station.name.value(), "90s");
    assert_eq!(listed[0].url, "http://radio.test/listen/secret0.mp3");
}

#[tokio::test]
async fn a_replaced_list_link_stops_working() {
    let world = world(vec![song(1, 200)]);
    let user = world.user.clone();
    let list = list_of(world);
    let old = list.replace_link(&user).await.unwrap();
    let new = list.replace_link(&user).await.unwrap();
    let opened = list.open(secret_in(&old)).await;
    assert!(matches!(opened, Err(DomainError::NotFound(_))));
    assert!(list.open(secret_in(&new)).await.is_ok());
}

#[tokio::test]
async fn a_list_never_holds_the_stations_of_others() {
    let world = world(vec![song(1, 200)]);
    world.station().await;
    let list = list_of(world);
    let url = list.replace_link(&UserId::generate()).await.unwrap();
    assert!(list.open(secret_in(&url)).await.unwrap().is_empty());
}

fn list_of(world: World) -> StationList {
    StationList {
        links: world.store.clone(),
        secrets: Arc::new(FakeLinkSecrets::default()),
        cipher: Arc::new(FakeCipher),
        stations: Arc::new(world.service),
        public_url: "http://radio.test".into(),
    }
}

fn secret_in(url: &str) -> &str {
    url.strip_prefix("http://radio.test/playlist/")
        .and_then(|file| file.strip_suffix(".m3u"))
        .unwrap()
}
