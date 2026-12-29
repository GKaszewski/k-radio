use crate::library::PlaylistId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    Artist(String),
    Playlist(PlaylistId),
}
