use domain::errors::DomainError;
use domain::library::LibraryLogin;
use domain::ports::{DirectoryEntryId, StationDirectoryPort};

use crate::client::SubsonicClient;

#[async_trait::async_trait]
impl StationDirectoryPort for SubsonicClient {
    async fn may_edit(&self, login: &LibraryLogin) -> Result<bool, DomainError> {
        let payload = self
            .call(login, "getUser", &[("username", &login.username)])
            .await?;
        Ok(payload.user.is_some_and(|user| user.admin_role))
    }

    async fn add(
        &self,
        login: &LibraryLogin,
        name: &str,
        stream_url: &str,
    ) -> Result<DirectoryEntryId, DomainError> {
        let parameters = [("name", name), ("streamUrl", stream_url)];
        self.call(login, "createInternetRadioStation", &parameters)
            .await?;

        self.call(login, "getInternetRadioStations", &[])
            .await?
            .internet_radio_stations
            .internet_radio_station
            .into_iter()
            .find(|entry| entry.stream_url == stream_url)
            .map(|entry| DirectoryEntryId(entry.id))
            .ok_or_else(|| DomainError::Unavailable("the added station was not listed".into()))
    }

    async fn update(
        &self,
        login: &LibraryLogin,
        id: &DirectoryEntryId,
        name: &str,
        stream_url: &str,
    ) -> Result<(), DomainError> {
        let parameters = [
            ("id", id.0.as_str()),
            ("name", name),
            ("streamUrl", stream_url),
        ];
        self.call(login, "updateInternetRadioStation", &parameters)
            .await
            .map(|_| ())
    }

    async fn remove(&self, login: &LibraryLogin, id: &DirectoryEntryId) -> Result<(), DomainError> {
        self.call(login, "deleteInternetRadioStation", &[("id", &id.0)])
            .await
            .map(|_| ())
    }
}
