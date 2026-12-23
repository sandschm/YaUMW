//! Access to Epic Games through the unofficial web API of its launcher.

use std::collections::HashMap;

use reqwest::blocking::Client;
use serde::Deserialize;
use url::Url;

use super::{
    AccountError, Grant, Service, TokenEndpoint, TokenResponse, client, read_json, read_tokens,
};
use crate::secrets::Secret;

// Public identifiers of the Epic Games Launcher, as used by other open source
// launchers such as Legendary. They identify the client software and are not
// credentials of a user.
const CLIENT_ID: &str = "34a02cf8f4414e29b15921876da36f9a";
const CLIENT_SECRET: &str = "daafbccc737745039dffe53d94fc76cf";

const LOGIN_URL: &str = "https://www.epicgames.com/id/login";
const REDIRECT_HOST: &str = "www.epicgames.com";
const REDIRECT_PATH: &str = "/id/api/redirect";
const TOKEN_URL: &str =
    "https://account-public-service-prod03.ol.epicgames.com/account/api/oauth/token";
const ASSETS_URL: &str = "https://launcher-public-service-prod06.ol.epicgames.com/launcher/api/public/assets/Windows?label=Live";

pub fn login_url() -> Result<String, AccountError> {
    let invalid =
        |error: url::ParseError| AccountError::InvalidResponse(Service::Epic, error.to_string());
    let redirect = Url::parse_with_params(
        &format!("https://{REDIRECT_HOST}{REDIRECT_PATH}"),
        [("clientId", CLIENT_ID), ("responseType", "code")],
    )
    .map_err(invalid)?;
    Url::parse_with_params(LOGIN_URL, [("redirectUrl", redirect.as_str())])
        .map(String::from)
        .map_err(invalid)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RedirectPage {
    authorization_code: Option<String>,
}

/// Epic shows the code as the text of the page after the sign-in.
pub fn authorization_code(address: &str, text: &str) -> Option<Secret> {
    let url = Url::parse(address).ok()?;
    let is_redirect = url.scheme() == "https"
        && url.host_str() == Some(REDIRECT_HOST)
        && url.path() == REDIRECT_PATH;
    if !is_redirect {
        return None;
    }
    let page: RedirectPage = serde_json::from_str(text).ok()?;
    page.authorization_code
        .filter(|code| !code.is_empty())
        .map(Secret::new)
}

#[derive(Debug, Clone)]
pub struct EpicClient {
    http: Client,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Asset {
    app_name: String,
    build_version: String,
}

impl EpicClient {
    pub fn new() -> Result<Self, AccountError> {
        Ok(Self {
            http: client(Service::Epic)?,
        })
    }

    /// The newest version of everything in the library of the user.
    pub fn latest_versions(
        &self,
        access_token: &Secret,
    ) -> Result<HashMap<String, String>, AccountError> {
        let response = self
            .http
            .get(ASSETS_URL)
            .bearer_auth(access_token.expose())
            .send()
            .map_err(|error| AccountError::http(Service::Epic, error))?;
        let assets: Vec<Asset> = read_json(Service::Epic, response)?;
        Ok(assets
            .into_iter()
            .map(|asset| (asset.app_name, asset.build_version))
            .collect())
    }
}

impl TokenEndpoint for EpicClient {
    fn service(&self) -> Service {
        Service::Epic
    }

    fn request_token(&self, grant: Grant<'_>) -> Result<TokenResponse, AccountError> {
        let (kind, field, value) = match grant {
            Grant::AuthorizationCode(code) => ("authorization_code", "code", code),
            Grant::RefreshToken(token) => ("refresh_token", "refresh_token", token),
        };
        let response = self
            .http
            .post(TOKEN_URL)
            .basic_auth(CLIENT_ID, Some(CLIENT_SECRET))
            .form(&[
                ("grant_type", kind),
                (field, value.expose()),
                ("token_type", "eg1"),
            ])
            .send()
            .map_err(|error| AccountError::http(Service::Epic, error))?;
        read_tokens(Service::Epic, response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"{"redirectUrl":"https://localhost/launcher/authorized?code=abc","authorizationCode":"abc","sid":null}"#;

    #[test]
    fn code_is_only_read_from_the_page_of_epic() {
        let address = "https://www.epicgames.com/id/api/redirect?clientId=x&responseType=code";
        assert_eq!(authorization_code(address, PAGE), Some(Secret::new("abc")));
        for address in [
            "https://evil.example/id/api/redirect",
            "https://www.epicgames.com.evil.example/id/api/redirect",
            "http://www.epicgames.com/id/api/redirect",
            "https://www.epicgames.com/id/login",
            "not a url",
        ] {
            assert_eq!(authorization_code(address, PAGE), None, "{address}");
        }
    }

    #[test]
    fn pages_without_a_code_are_ignored() {
        let address = "https://www.epicgames.com/id/api/redirect";
        for text in ["", "<html>", "{}", r#"{"authorizationCode":null}"#] {
            assert_eq!(authorization_code(address, text), None, "{text}");
        }
    }

    #[test]
    fn login_url_points_to_epic_and_omits_the_client_secret() {
        let url = login_url().unwrap();
        assert!(url.starts_with(
            "https://www.epicgames.com/id/login?redirectUrl=https%3A%2F%2Fwww.epicgames.com"
        ));
        assert!(url.contains(CLIENT_ID));
        assert!(!url.contains(CLIENT_SECRET));
    }
}
