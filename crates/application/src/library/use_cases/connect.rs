use std::sync::Arc;

use domain::errors::DomainError;
use domain::library::{CredentialCipher, LibraryAddress, LibraryConnection, LibraryLogin};
use domain::ports::{LibraryConnectionCommandPort, LibraryConnectionQueryPort, MusicCataloguePort};
use domain::user::UserId;

use crate::library::LibraryService;
use crate::station::StationDirectory;

pub struct ConnectCommand {
    pub user_id: UserId,
    pub address: LibraryAddress,
    pub username: String,
    pub password: String,
}

pub struct Deps {
    pub connections: Arc<dyn LibraryConnectionCommandPort>,
    pub known: Arc<dyn LibraryConnectionQueryPort>,
    pub catalogue: Arc<dyn MusicCataloguePort>,
    pub cipher: Arc<dyn CredentialCipher>,
    pub library: Arc<LibraryService>,
    pub directory: Arc<StationDirectory>,
}

#[tracing::instrument(skip_all, fields(user_id = %cmd.user_id))]
pub async fn execute(cmd: ConnectCommand, deps: &Deps) -> Result<usize, DomainError> {
    let login = LibraryLogin {
        address: cmd.address,
        username: cmd.username.trim().to_string(),
        password: cmd.password,
    };
    deps.catalogue.check(&login).await?;

    let password = deps.cipher.encrypt(login.password.as_bytes())?;
    let mut connection =
        LibraryConnection::new(cmd.user_id.clone(), login.address, login.username, password);
    if let Some(previous) = deps.known.find(&cmd.user_id).await? {
        connection.counts_plays = previous.counts_plays;
        if previous.address == connection.address {
            connection.publishes_stations = previous.publishes_stations;
        } else {
            deps.directory.leave_library(&cmd.user_id).await?;
        }
    }
    deps.connections.save(&connection).await?;
    deps.library.refresh(&cmd.user_id).await
}
