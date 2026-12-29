use crate::library::PlaylistId;
use crate::track::Genre;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Exclusion {
    Genre(Genre),
    Artist(String),
    Playlist(PlaylistId),
}
