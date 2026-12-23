//! Optional sign-ins to GOG and Epic Games.
//!
//! The user signs in on the web page of the provider. YaUMW only gets to see
//! a one-time code and exchanges it for a token.

pub mod epic;
pub mod gog;

use std::fmt;

use reqwest::StatusCode;
use reqwest::blocking::Response;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use thiserror::Error;

use crate::secrets::{Secret, SecretError, SecretStore};
use crate::tr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Service {
    Gog,
    Epic,
}

impl Service {
    pub const ALL: [Self; 2] = [Self::Gog, Self::Epic];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Gog => "GOG",
            Self::Epic => "Epic Games",
        }
    }

    /// Address of the provider's own sign-in page.
    pub fn login_url(self) -> Result<String, AccountError> {
        match self {
            Self::Gog => gog::login_url(),
            Self::Epic => epic::login_url(),
        }
    }

    /// Extracts the one-time code if the page is the one after a sign-in.
    pub fn authorization_code(self, address: &str, text: &str) -> Option<Secret> {
        match self {
            Self::Gog => gog::authorization_code(address),
            Self::Epic => epic::authorization_code(address, text),
        }
    }
}

impl fmt::Display for Service {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.pad(self.name())
    }
}

#[derive(Debug, Error)]
pub enum AccountError {
    #[error("{}", tr!("Not signed in to {}", "Nicht bei {} angemeldet", .0))]
    NotLoggedIn(Service),
    #[error("{}", tr!("{} rejected the sign-in (HTTP {}). Please sign in again", "{} hat die Anmeldung abgelehnt (HTTP {}). Bitte neu anmelden", .0, .1))]
    Rejected(Service, u16),
    #[error("{}", tr!("{} answers with HTTP {}", "{} antwortet mit HTTP {}", .0, .1))]
    UnexpectedStatus(Service, u16),
    #[error("{}", tr!("Connection to {} failed: {}", "Verbindung zu {} fehlgeschlagen: {}", .0, .1))]
    Http(Service, reqwest::Error),
    #[error("{}", tr!("Unexpected answer from {}: {}", "Unerwartete Antwort von {}: {}", .0, .1))]
    InvalidResponse(Service, String),
    #[error(transparent)]
    Secret(#[from] SecretError),
}

impl AccountError {
    /// Requests can carry secrets in the address, so it is dropped here.
    fn http(service: Service, error: reqwest::Error) -> Self {
        Self::Http(service, error.without_url())
    }
}

/// What is offered in return for an access token.
#[derive(Debug, Clone, Copy)]
pub enum Grant<'a> {
    AuthorizationCode(&'a Secret),
    RefreshToken(&'a Secret),
}

#[derive(Debug, Clone)]
pub struct TokenResponse {
    pub access_token: Secret,
    pub refresh_token: Secret,
}

#[derive(Deserialize)]
struct RawTokenResponse {
    access_token: String,
    refresh_token: String,
}

impl From<RawTokenResponse> for TokenResponse {
    fn from(raw: RawTokenResponse) -> Self {
        Self {
            access_token: Secret::new(raw.access_token),
            refresh_token: Secret::new(raw.refresh_token),
        }
    }
}

pub trait TokenEndpoint: Send + Sync {
    fn service(&self) -> Service;
    fn request_token(&self, grant: Grant<'_>) -> Result<TokenResponse, AccountError>;
}

/// Turns the stored refresh token into short-lived access tokens.
pub struct Session {
    endpoint: Box<dyn TokenEndpoint>,
    store: Box<dyn SecretStore>,
}

impl Session {
    pub fn new(endpoint: impl TokenEndpoint + 'static, store: impl SecretStore + 'static) -> Self {
        Self {
            endpoint: Box::new(endpoint),
            store: Box::new(store),
        }
    }

    pub fn is_signed_in(&self) -> Result<bool, AccountError> {
        Ok(self.store.load()?.is_some())
    }

    /// Completes a sign-in and remembers it.
    pub fn login(&self, code: &Secret) -> Result<Secret, AccountError> {
        self.redeem(Grant::AuthorizationCode(code))
    }

    /// Returns a fresh access token for the stored sign-in.
    pub fn access_token(&self) -> Result<Secret, AccountError> {
        let refresh_token = self
            .store
            .load()?
            .ok_or_else(|| AccountError::NotLoggedIn(self.endpoint.service()))?;
        self.redeem(Grant::RefreshToken(&refresh_token))
    }

    pub fn logout(&self) -> Result<(), AccountError> {
        Ok(self.store.delete()?)
    }

    fn redeem(&self, grant: Grant<'_>) -> Result<Secret, AccountError> {
        let tokens = self.endpoint.request_token(grant)?;
        // The old refresh token may be worthless now, so the newest is kept.
        self.store.save(&tokens.refresh_token)?;
        Ok(tokens.access_token)
    }
}

/// Without a valid sign-in the providers redirect to a web page. Redirects are
/// therefore treated as an answer instead of being followed.
fn client(service: Service) -> Result<reqwest::blocking::Client, AccountError> {
    reqwest::blocking::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|error| AccountError::http(service, error))
}

fn ensure_success(service: Service, response: Response) -> Result<Response, AccountError> {
    let status = response.status();
    match status {
        _ if status.is_success() => Ok(response),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            Err(AccountError::Rejected(service, status.as_u16()))
        }
        _ if status.is_redirection() => Err(AccountError::Rejected(service, status.as_u16())),
        _ => Err(AccountError::UnexpectedStatus(service, status.as_u16())),
    }
}

fn read_json<T: DeserializeOwned>(service: Service, response: Response) -> Result<T, AccountError> {
    ensure_success(service, response)?
        .json()
        .map_err(|error| AccountError::http(service, error))
}

/// A refused token request means that the stored sign-in is worthless.
fn read_tokens(service: Service, response: Response) -> Result<TokenResponse, AccountError> {
    if response.status().is_client_error() {
        return Err(AccountError::Rejected(service, response.status().as_u16()));
    }
    read_json::<RawTokenResponse>(service, response).map(TokenResponse::from)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    #[derive(Default, Clone)]
    struct MemoryStore(Arc<Mutex<Option<Secret>>>);

    impl SecretStore for MemoryStore {
        fn load(&self) -> Result<Option<Secret>, SecretError> {
            Ok(self.0.lock().unwrap().clone())
        }
        fn save(&self, secret: &Secret) -> Result<(), SecretError> {
            *self.0.lock().unwrap() = Some(secret.clone());
            Ok(())
        }
        fn delete(&self) -> Result<(), SecretError> {
            *self.0.lock().unwrap() = None;
            Ok(())
        }
    }

    /// Answers with tokens derived from the grant, or rejects everything.
    struct FakeEndpoint {
        accepts: bool,
    }

    impl TokenEndpoint for FakeEndpoint {
        fn service(&self) -> Service {
            Service::Gog
        }

        fn request_token(&self, grant: Grant<'_>) -> Result<TokenResponse, AccountError> {
            if !self.accepts {
                return Err(AccountError::Rejected(Service::Gog, 400));
            }
            let origin = match grant {
                Grant::AuthorizationCode(code) => format!("code-{}", code.expose()),
                Grant::RefreshToken(token) => format!("refresh-{}", token.expose()),
            };
            Ok(TokenResponse {
                access_token: Secret::new(format!("access-{origin}")),
                refresh_token: Secret::new(format!("next-{origin}")),
            })
        }
    }

    fn session(accepts: bool, stored: Option<&str>) -> (Session, MemoryStore) {
        let store = MemoryStore(Arc::new(Mutex::new(stored.map(Secret::new))));
        (Session::new(FakeEndpoint { accepts }, store.clone()), store)
    }

    #[test]
    fn login_stores_the_refresh_token() {
        let (session, store) = session(true, None);
        assert!(!session.is_signed_in().unwrap());
        let access = session.login(&Secret::new("x")).unwrap();
        assert_eq!(access, Secret::new("access-code-x"));
        assert_eq!(store.load().unwrap(), Some(Secret::new("next-code-x")));
        assert!(session.is_signed_in().unwrap());
    }

    #[test]
    fn renewal_replaces_the_stored_token() {
        let (session, store) = session(true, Some("old"));
        let access = session.access_token().unwrap();
        assert_eq!(access, Secret::new("access-refresh-old"));
        assert_eq!(store.load().unwrap(), Some(Secret::new("next-refresh-old")));
    }

    #[test]
    fn missing_login_is_reported() {
        let result = session(true, None).0.access_token();
        assert!(matches!(
            result,
            Err(AccountError::NotLoggedIn(Service::Gog))
        ));
    }

    #[test]
    fn rejected_renewal_keeps_the_stored_token() {
        let (session, store) = session(false, Some("old"));
        assert!(matches!(
            session.access_token(),
            Err(AccountError::Rejected(_, 400))
        ));
        assert_eq!(store.load().unwrap(), Some(Secret::new("old")));
    }

    #[test]
    fn logout_removes_the_token() {
        let (session, store) = session(true, Some("old"));
        session.logout().unwrap();
        assert_eq!(store.load().unwrap(), None);
    }
}
