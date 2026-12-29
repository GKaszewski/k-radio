use std::str::FromStr;

use chrono::{DateTime, Utc};

use domain::errors::DomainError;

pub fn db_err(error: sqlx::Error) -> DomainError {
    DomainError::Unavailable(format!("database: {error}"))
}

pub fn malformed() -> DomainError {
    DomainError::Unavailable("database: a stored row is malformed".into())
}

pub fn parsed<T: FromStr>(stored: &str) -> Result<T, DomainError> {
    stored.parse().map_err(|_| malformed())
}

pub fn instant(milliseconds: i64) -> Result<DateTime<Utc>, DomainError> {
    DateTime::from_timestamp_millis(milliseconds).ok_or_else(malformed)
}

pub fn to_json(value: &impl serde::Serialize) -> Result<String, DomainError> {
    serde_json::to_string(value).map_err(|_| malformed())
}

pub fn from_json<T: serde::de::DeserializeOwned>(stored: &str) -> Result<T, DomainError> {
    serde_json::from_str(stored).map_err(|_| malformed())
}
