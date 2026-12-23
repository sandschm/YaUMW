//! Access to GOG through its unofficial web API.

use quick_xml::Reader;
use quick_xml::events::Event;
use reqwest::StatusCode;
use reqwest::blocking::Client;
use serde::Deserialize;
use url::Url;

use super::{
    AccountError, Grant, Service, TokenEndpoint, TokenResponse, client, ensure_success, read_json,
    read_tokens,
};
use crate::checksum::{Algorithm, Checksum};
use crate::secrets::Secret;
use crate::tr;

// Public identifiers of the GOG Galaxy client, documented at
// https://gogapidocs.readthedocs.io/en/latest/auth.html. They identify the
// client software and are not credentials of a user.
const CLIENT_ID: &str = "46899977096215655";
const CLIENT_SECRET: &str = "9d85c43b1482497dbbce61f6e4aa173a433796eeae2ca8c5f6129f2dc4de46d9";
const REDIRECT_URI: &str = "https://embed.gog.com/on_login_success?origin=client";

const AUTH_URL: &str = "https://auth.gog.com/auth";
const REDIRECT_HOST: &str = "embed.gog.com";
const REDIRECT_PATH: &str = "/on_login_success";

/// Address of GOG's own login page.
pub fn login_url() -> Result<String, AccountError> {
    let parameters = [
        ("client_id", CLIENT_ID),
        ("redirect_uri", REDIRECT_URI),
        ("response_type", "code"),
        ("layout", "client2"),
    ];
    Url::parse_with_params(AUTH_URL, parameters)
        .map(String::from)
        .map_err(|error| AccountError::InvalidResponse(Service::Gog, error.to_string()))
}

/// Extracts the one-time login code if `address` is GOG's success page.
pub fn authorization_code(address: &str) -> Option<Secret> {
    let url = Url::parse(address).ok()?;
    let is_success_page = url.scheme() == "https"
        && url.host_str() == Some(REDIRECT_HOST)
        && url.path() == REDIRECT_PATH;
    if !is_success_page {
        return None;
    }
    url.query_pairs()
        .find(|(key, value)| key == "code" && !value.is_empty())
        .map(|(_, value)| Secret::new(value))
}

const TOKEN_URL: &str = "https://auth.gog.com/token";
const API_HOST: &str = "api.gog.com";

/// An offline installer for Windows in one language.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Installer {
    pub name: String,
    os: String,
    pub language: String,
    pub version: Option<String>,
    pub files: Vec<InstallerFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct InstallerFile {
    pub size: u64,
    pub downlink: String,
}

/// A time-limited address of an installer file.
#[derive(Debug, Clone, Deserialize)]
pub struct ResolvedDownload {
    #[serde(rename = "downlink")]
    pub url: String,
    #[serde(rename = "checksum")]
    checksum_url: Option<String>,
}

#[derive(Deserialize)]
struct Product {
    downloads: Downloads,
}

#[derive(Deserialize)]
struct Downloads {
    installers: Vec<Installer>,
}

#[derive(Debug, Clone)]
pub struct GogClient {
    http: Client,
}

impl GogClient {
    pub fn new() -> Result<Self, AccountError> {
        Ok(Self {
            http: client(Service::Gog)?,
        })
    }

    /// Lists the Windows installers of a game. Works without a login.
    pub fn windows_installers(&self, product_id: u64) -> Result<Vec<Installer>, AccountError> {
        let url = format!("https://{API_HOST}/products/{product_id}?expand=downloads");
        let product: Product =
            read_json(Service::Gog, self.http.get(url).send().map_err(connection)?)?;
        Ok(only_windows(product.downloads.installers))
    }

    /// Asks for the real download address of an owned installer file.
    pub fn resolve(
        &self,
        file: &InstallerFile,
        access_token: &Secret,
    ) -> Result<ResolvedDownload, AccountError> {
        ensure_api_address(&file.downlink)?;
        let request = self
            .http
            .get(&file.downlink)
            .bearer_auth(access_token.expose());
        read_json(Service::Gog, request.send().map_err(connection)?)
    }

    /// Reads the checksum that GOG publishes for a file, if there is one.
    pub fn checksum(&self, download: &ResolvedDownload) -> Result<Option<Checksum>, AccountError> {
        let Some(url) = download
            .checksum_url
            .as_deref()
            .filter(|url| !url.is_empty())
        else {
            return Ok(None);
        };
        let response = self.http.get(url).send().map_err(connection)?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let body = ensure_success(Service::Gog, response)?
            .text()
            .map_err(connection)?;
        checksum_from_xml(&body).map(Some)
    }
}

impl TokenEndpoint for GogClient {
    fn service(&self) -> Service {
        Service::Gog
    }

    fn request_token(&self, grant: Grant<'_>) -> Result<TokenResponse, AccountError> {
        let mut parameters = vec![("client_id", CLIENT_ID), ("client_secret", CLIENT_SECRET)];
        match grant {
            Grant::AuthorizationCode(code) => parameters.extend([
                ("grant_type", "authorization_code"),
                ("code", code.expose()),
                ("redirect_uri", REDIRECT_URI),
            ]),
            Grant::RefreshToken(token) => parameters.extend([
                ("grant_type", "refresh_token"),
                ("refresh_token", token.expose()),
            ]),
        }
        let response = self
            .http
            .get(TOKEN_URL)
            .query(&parameters)
            .send()
            .map_err(connection)?;
        read_tokens(Service::Gog, response)
    }
}

fn only_windows(installers: Vec<Installer>) -> Vec<Installer> {
    installers
        .into_iter()
        .filter(|installer| installer.os == "windows")
        .collect()
}

/// The access token must only ever be sent to GOG itself.
fn ensure_api_address(address: &str) -> Result<(), AccountError> {
    let is_api = Url::parse(address)
        .is_ok_and(|url| url.scheme() == "https" && url.host_str() == Some(API_HOST));
    if is_api {
        Ok(())
    } else {
        Err(AccountError::InvalidResponse(
            Service::Gog,
            tr!(
                "Download address does not belong to GOG",
                "Download-Adresse gehört nicht zu GOG"
            ),
        ))
    }
}

fn connection(error: reqwest::Error) -> AccountError {
    AccountError::http(Service::Gog, error)
}

/// The document looks like `<file name="…" md5="…" total_size="…">…</file>`.
fn checksum_from_xml(xml: &str) -> Result<Checksum, AccountError> {
    let invalid = |reason: String| {
        AccountError::InvalidResponse(
            Service::Gog,
            tr!("Checksum: {reason}", "Prüfsumme: {reason}"),
        )
    };
    let mut reader = Reader::from_str(xml);
    loop {
        match reader
            .read_event()
            .map_err(|error| invalid(error.to_string()))?
        {
            Event::Start(tag) | Event::Empty(tag) if tag.name().as_ref() == "file" => {
                let attribute = tag
                    .try_get_attribute("md5")
                    .map_err(|error| invalid(error.to_string()))?
                    .ok_or_else(|| {
                        invalid(tr!("attribute md5 is missing", "Attribut md5 fehlt"))
                    })?;
                return Checksum::parse(Algorithm::Md5, &attribute.value).ok_or_else(|| {
                    invalid(tr!("not a valid MD5 value", "kein gültiger MD5-Wert"))
                });
            }
            Event::Eof => {
                return Err(invalid(tr!(
                    "element file is missing",
                    "Element file fehlt"
                )));
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_is_read_from_the_success_page() {
        let code =
            authorization_code("https://embed.gog.com/on_login_success?origin=client&code=a%2Bb");
        assert_eq!(code, Some(Secret::new("a+b")));
    }

    #[test]
    fn code_is_ignored_on_other_pages() {
        for address in [
            "https://evil.example/on_login_success?code=abc",
            "https://embed.gog.com.evil.example/on_login_success?code=abc",
            "http://embed.gog.com/on_login_success?code=abc",
            "https://embed.gog.com/other?code=abc",
            "https://embed.gog.com/on_login_success?origin=client",
            "https://embed.gog.com/on_login_success?code=",
            "not a url",
        ] {
            assert_eq!(authorization_code(address), None, "{address}");
        }
    }

    #[test]
    fn login_url_points_to_gog_and_omits_the_client_secret() {
        let url = login_url().unwrap();
        assert!(url.starts_with("https://auth.gog.com/auth?client_id="));
        assert!(!url.contains(CLIENT_SECRET));
    }

    const PRODUCT: &str = r#"{"id":1,"title":"Test","downloads":{"installers":[
        {"id":"w","name":"Test","os":"mac","language":"en","version":"1","files":[]},
        {"id":"m","name":"Test","os":"windows","language":"en","version":null,"files":[
            {"id":"en2installer0","size":42,"downlink":"https://api.gog.com/products/1/downlink/installer/en2installer0"}]}
    ]}}"#;

    #[test]
    fn only_windows_installers_are_kept() {
        let product: Product = serde_json::from_str(PRODUCT).unwrap();
        let installers = only_windows(product.downloads.installers);
        assert_eq!(installers.len(), 1);
        assert_eq!(installers[0].files[0].size, 42);
        assert_eq!(installers[0].version, None);
    }

    #[test]
    fn token_is_only_sent_to_the_api_host() {
        assert!(ensure_api_address("https://api.gog.com/products/1/downlink").is_ok());
        for address in [
            "https://evil.example/products/1",
            "https://api.gog.com.evil.example/",
            "http://api.gog.com/products/1",
            "https://api.gog.com@evil.example/",
        ] {
            assert!(ensure_api_address(address).is_err(), "{address}");
        }
    }

    #[test]
    fn md5_is_read_from_the_checksum_document() {
        let xml = r#"<file name="a.pkg" md5="D41D8CD98F00B204E9800998ECF8427E" total_size="0"><chunk id="0"/></file>"#;
        let expected = Checksum::parse(Algorithm::Md5, "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(checksum_from_xml(xml).ok(), expected);
    }

    #[test]
    fn broken_checksum_documents_are_rejected() {
        for xml in ["", "<html></html>", "<file/>", r#"<file md5="xyz"/>"#] {
            assert!(checksum_from_xml(xml).is_err(), "{xml}");
        }
    }
}
