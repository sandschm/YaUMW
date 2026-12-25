//! Plain text requests for public, unauthenticated services.

use std::time::Duration;

use reqwest::StatusCode;
use reqwest::blocking::Client;
use thiserror::Error;

use crate::tr;

const TIMEOUT: Duration = Duration::from_secs(30);
const USER_AGENT: &str = concat!("yaumw/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Error)]
#[error("{}", tr!("Request failed: {}", "Abfrage fehlgeschlagen: {}", .0))]
pub struct HttpError(#[from] reqwest::Error);

impl HttpError {
    /// Whether the server answers but does not have what was asked for.
    pub fn is_missing(&self) -> bool {
        self.0.status() == Some(StatusCode::NOT_FOUND)
    }
}

pub trait TextFetcher: Send + Sync {
    fn fetch(&self, url: &str) -> Result<String, HttpError>;
}

#[derive(Debug, Clone)]
pub struct HttpFetcher(Client);

impl HttpFetcher {
    pub fn new() -> Result<Self, HttpError> {
        Ok(Self(client(TIMEOUT)?))
    }
}

impl TextFetcher for HttpFetcher {
    fn fetch(&self, url: &str) -> Result<String, HttpError> {
        Ok(self.0.get(url).send()?.error_for_status()?.text()?)
    }
}

pub(crate) fn client(timeout: Duration) -> Result<Client, reqwest::Error> {
    Client::builder()
        .https_only(true)
        .user_agent(USER_AGENT)
        .timeout(timeout)
        .build()
}
