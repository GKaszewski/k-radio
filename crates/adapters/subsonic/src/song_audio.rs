use std::path::Path;

use reqwest::Response;
use reqwest::header::CONTENT_TYPE;
use tokio::io::AsyncWriteExt;

use domain::errors::DomainError;
use domain::library::LibraryLogin;
use domain::ports::SongAudioPort;
use domain::track::TrackId;

use crate::client::{SubsonicClient, unreachable};
use crate::response::parse;

#[async_trait::async_trait]
impl SongAudioPort for SubsonicClient {
    async fn fetch(
        &self,
        login: &LibraryLogin,
        id: &TrackId,
        destination: &Path,
    ) -> Result<(), DomainError> {
        let parameters = [("id", id.value()), ("format", "raw")];
        let response = self.send(login, "stream", &parameters).await?;

        if is_a_message(&response) {
            let body = response.text().await.map_err(unreachable)?;
            parse(&body)?;
            return Err(DomainError::Unavailable(
                "the music library sent no audio".into(),
            ));
        }

        save(response, destination).await
    }
}

fn is_a_message(response: &Response) -> bool {
    response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|kind| kind.contains("json") || kind.contains("xml") || kind.contains("html"))
}

async fn save(mut response: Response, destination: &Path) -> Result<(), DomainError> {
    let mut file = tokio::fs::File::create(destination)
        .await
        .map_err(not_saved)?;
    while let Some(chunk) = response.chunk().await.map_err(unreachable)? {
        file.write_all(&chunk).await.map_err(not_saved)?;
    }
    file.flush().await.map_err(not_saved)
}

fn not_saved(error: std::io::Error) -> DomainError {
    DomainError::Unavailable(format!("the song could not be saved: {error}"))
}
