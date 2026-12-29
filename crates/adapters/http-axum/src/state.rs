use std::sync::Arc;

use application::broadcast::Broadcaster;
use application::library::{Favourites, LibraryService};
use application::station::{StationDirectory, StationList, StationService};
use config::{AuthConfig, ServerConfig};
use domain::library::CredentialCipher;
use domain::ports::{
    AuthServicePort, LibraryConnectionCommandPort, LibraryConnectionQueryPort, MusicCataloguePort,
    PasswordHasherPort, RefreshSessionCommandPort, RefreshSessionQueryPort, TrackCachePort,
    UserCommandPort, UserQueryPort,
};

#[derive(Clone)]
pub struct AuthState {
    pub user_command: Arc<dyn UserCommandPort>,
    pub user_query: Arc<dyn UserQueryPort>,
    pub password_hasher: Arc<dyn PasswordHasherPort>,
    pub auth_service: Arc<dyn AuthServicePort>,
    pub refresh_session_command: Arc<dyn RefreshSessionCommandPort>,
    pub refresh_session_query: Arc<dyn RefreshSessionQueryPort>,
    pub config: AuthConfig,
}

#[derive(Clone)]
pub struct LibraryState {
    pub connection_command: Arc<dyn LibraryConnectionCommandPort>,
    pub connection_query: Arc<dyn LibraryConnectionQueryPort>,
    pub catalogue: Arc<dyn MusicCataloguePort>,
    pub tracks: Arc<dyn TrackCachePort>,
    pub cipher: Arc<dyn CredentialCipher>,
    pub service: Arc<LibraryService>,
    pub favourites: Arc<Favourites>,
    pub directory: Arc<StationDirectory>,
}

#[derive(Clone)]
pub struct AppState {
    pub auth: AuthState,
    pub library: LibraryState,
    pub stations: Arc<StationService>,
    pub station_list: Arc<StationList>,
    pub broadcaster: Arc<Broadcaster>,
    pub server: ServerConfig,
}
