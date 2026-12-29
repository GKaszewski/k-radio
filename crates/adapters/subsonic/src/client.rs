use std::time::Duration;

use md5::{Digest, Md5};
use reqwest::{Client, Response};

use domain::errors::DomainError;
use domain::library::LibraryLogin;

use crate::response::{Payload, parse};

const API_VERSION: &str = "1.16.1";
const CLIENT_NAME: &str = "k-radio";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const READ_TIMEOUT: Duration = Duration::from_secs(30);

pub struct SubsonicClient {
    http: Client,
}

impl SubsonicClient {
    pub fn new() -> Result<Self, DomainError> {
        let http = Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .read_timeout(READ_TIMEOUT)
            .build()
            .map_err(unreachable)?;
        Ok(Self { http })
    }

    pub(crate) async fn call(
        &self,
        login: &LibraryLogin,
        endpoint: &str,
        parameters: &[(&str, &str)],
    ) -> Result<Payload, DomainError> {
        let body = self
            .send(login, endpoint, parameters)
            .await?
            .text()
            .await
            .map_err(unreachable)?;
        parse(&body)
    }

    pub(crate) async fn send(
        &self,
        login: &LibraryLogin,
        endpoint: &str,
        parameters: &[(&str, &str)],
    ) -> Result<Response, DomainError> {
        let salt = uuid::Uuid::new_v4().simple().to_string();
        let token = token(&login.password, &salt);

        self.http
            .get(format!("{}/rest/{endpoint}", login.address.value()))
            .query(&[
                ("u", login.username.as_str()),
                ("t", &token),
                ("s", &salt),
                ("v", API_VERSION),
                ("c", CLIENT_NAME),
                ("f", "json"),
            ])
            .query(parameters)
            .send()
            .await
            .and_then(Response::error_for_status)
            .map_err(unreachable)
    }
}

pub(crate) fn unreachable(error: reqwest::Error) -> DomainError {
    DomainError::Unavailable(format!(
        "the music library did not answer: {}",
        error.without_url()
    ))
}

fn token(password: &str, salt: &str) -> String {
    Md5::digest(format!("{password}{salt}"))
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
