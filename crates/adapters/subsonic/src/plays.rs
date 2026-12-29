use chrono::{DateTime, Utc};

use domain::errors::DomainError;
use domain::library::LibraryLogin;
use domain::ports::PlayReportPort;
use domain::track::TrackId;

use crate::client::SubsonicClient;

#[async_trait::async_trait]
impl PlayReportPort for SubsonicClient {
    async fn report(
        &self,
        login: &LibraryLogin,
        id: &TrackId,
        heard_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        let time = heard_at.timestamp_millis().to_string();
        let parameters = [
            ("id", id.value()),
            ("time", time.as_str()),
            ("submission", "true"),
        ];
        self.call(login, "scrobble", &parameters).await.map(|_| ())
    }
}
