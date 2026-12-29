use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use domain::errors::DomainError;
use domain::library::Playlist;
use domain::ports::{MusicCataloguePort, TrackCachePort};
use domain::user::UserId;

use crate::library::LibraryService;

pub struct Deps {
    pub tracks: Arc<dyn TrackCachePort>,
    pub catalogue: Arc<dyn MusicCataloguePort>,
    pub library: Arc<LibraryService>,
}

pub struct RuleOptions {
    pub artists: Vec<String>,
    pub genres: Vec<String>,
    pub playlists: Vec<Playlist>,
    pub has_charts: bool,
}

pub async fn execute(user_id: &UserId, deps: &Deps) -> Result<RuleOptions, DomainError> {
    let tracks = deps.tracks.tracks(user_id).await?;
    let login = deps.library.login(user_id).await?;
    let mut playlists = deps.catalogue.playlists(&login).await?;
    playlists.sort_by_key(|playlist| playlist.name.to_lowercase());

    let artists: BTreeSet<(String, String)> = tracks
        .iter()
        .flat_map(|track| match track.credited_artists.is_empty() {
            true => std::slice::from_ref(&track.artist),
            false => track.credited_artists.as_slice(),
        })
        .map(|name| (name.to_lowercase(), name.clone()))
        .collect();
    let genres: BTreeMap<String, String> = tracks
        .iter()
        .flat_map(|track| &track.genres)
        .map(|genre| (genre.value().to_lowercase(), genre.value().to_string()))
        .collect();

    Ok(RuleOptions {
        artists: artists.into_iter().map(|(_, name)| name).collect(),
        genres: genres.into_values().collect(),
        playlists,
        has_charts: deps.library.has_charts(),
    })
}
