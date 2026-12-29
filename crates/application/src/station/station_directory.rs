use std::sync::Arc;

use domain::errors::DomainError;
use domain::ports::{
    LibraryConnectionCommandPort, StationCommandPort, StationDirectoryPort, StationQueryPort,
};
use domain::station::{Station, StationId};
use domain::user::UserId;

use crate::library::LibraryService;

pub struct StationDirectory {
    pub entries: Arc<dyn StationDirectoryPort>,
    pub stations: Arc<dyn StationQueryPort>,
    pub station_command: Arc<dyn StationCommandPort>,
    pub connections: Arc<dyn LibraryConnectionCommandPort>,
    pub library: Arc<LibraryService>,
}

impl StationDirectory {
    pub async fn publish(&self, station: &Station, stream_url: &str) -> Result<(), DomainError> {
        let is_wanted = match self.library.connection(&station.owner).await {
            Ok(connection) => connection.publishes_stations,
            Err(DomainError::NotFound(_)) => false,
            Err(error) => return Err(error),
        };
        if !is_wanted {
            return Ok(());
        }

        let login = self.library.login(&station.owner).await?;
        let name = station.name.value();
        match self.stations.directory_entry(&station.id).await? {
            Some(entry) => self.entries.update(&login, &entry, name, stream_url).await,
            None => {
                let entry = self.entries.add(&login, name, stream_url).await?;
                self.station_command
                    .remember_directory_entry(&station.id, Some(&entry))
                    .await
            }
        }
    }

    pub async fn withdraw(&self, owner: &UserId, id: &StationId) -> Result<(), DomainError> {
        let Some(entry) = self.stations.directory_entry(id).await? else {
            return Ok(());
        };
        let login = self.library.login(owner).await?;
        self.entries.remove(&login, &entry).await?;
        self.station_command
            .remember_directory_entry(id, None)
            .await
    }

    pub async fn leave_library(&self, user_id: &UserId) -> Result<(), DomainError> {
        for station in self.stations.owned_by(user_id).await? {
            if let Err(error) = self.withdraw(user_id, &station.id).await {
                tracing::warn!(station = %station.id, %error, "still listed in the old library");
                self.station_command
                    .remember_directory_entry(&station.id, None)
                    .await?;
            }
        }
        Ok(())
    }

    pub async fn switch(&self, user_id: &UserId, is_on: bool) -> Result<(), DomainError> {
        let mut connection = self.library.connection(user_id).await?;
        if is_on {
            let login = self.library.login(user_id).await?;
            if !self.entries.may_edit(&login).await? {
                return Err(DomainError::Forbidden(
                    "only a Navidrome admin account can add radio stations".into(),
                ));
            }
        } else {
            for station in self.stations.owned_by(user_id).await? {
                self.withdraw(user_id, &station.id).await?;
            }
        }
        connection.publishes_stations = is_on;
        self.connections.save(&connection).await
    }
}
