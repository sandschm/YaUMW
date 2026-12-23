//! Storage of credentials outside of configuration files.

use std::fmt;

use thiserror::Error;
use yaumw_windows::credentials;

use crate::tr;

/// A sensitive value that never shows up in debug output.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Hands out the plain value. Never log the result.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Secret(***)")
    }
}

#[derive(Debug, Error)]
pub enum SecretError {
    #[error("{}", tr!("Access to the Credential Manager failed: {}", "Zugriff auf die Anmeldeinformationsverwaltung fehlgeschlagen: {}", .0))]
    Store(String),
    #[error("{}", tr!("The stored sign-in is not valid text", "Die gespeicherte Anmeldung ist kein gültiger Text"))]
    InvalidEncoding,
}

/// Keeps exactly one secret.
pub trait SecretStore: Send + Sync {
    fn load(&self) -> Result<Option<Secret>, SecretError>;
    fn save(&self, secret: &Secret) -> Result<(), SecretError>;
    fn delete(&self) -> Result<(), SecretError>;
}

/// Stores the secret in the Credential Manager of the current user.
#[derive(Debug, Clone)]
pub struct CredentialStore {
    name: String,
}

impl CredentialStore {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

impl SecretStore for CredentialStore {
    fn load(&self) -> Result<Option<Secret>, SecretError> {
        let value =
            credentials::read(&self.name).map_err(|error| SecretError::Store(error.message()))?;
        value
            .map(|bytes| String::from_utf8(bytes).map(Secret::new))
            .transpose()
            .map_err(|_| SecretError::InvalidEncoding)
    }

    fn save(&self, secret: &Secret) -> Result<(), SecretError> {
        credentials::write(&self.name, secret.expose().as_bytes())
            .map_err(|error| SecretError::Store(error.message()))
    }

    fn delete(&self) -> Result<(), SecretError> {
        credentials::delete(&self.name).map_err(|error| SecretError::Store(error.message()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_hides_the_value() {
        assert_eq!(format!("{:?}", Secret::new("geheim")), "Secret(***)");
    }
}
