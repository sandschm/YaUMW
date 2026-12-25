//! Releases on GitHub, for programs that winget does not know.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::checksum::{Algorithm, Checksum};
use crate::http::{HttpError, TextFetcher};

/// Programs whose repository is known: name, publisher and repository.
const KNOWN: [(&str, &str, &str); 2] = [
    ("RustDesk", "RustDesk", "rustdesk/rustdesk"),
    (
        "SpiegelClient",
        "Sandro Schmidt",
        "sandschm/SpiegelDownloader",
    ),
];
/// Parts of file names that belong to other systems or processors.
const FOREIGN: [&str; 9] = [
    "aarch64", "arm64", "armv7", "darwin", "i686", "linux", "macos", "sciter", "x86-32",
];
const PREFERRED: [&str; 4] = ["x86_64", "x64", "amd64", "win64"];

/// Which program comes from which repository, by the name of the program.
#[derive(Debug, Clone, Default)]
pub struct Repositories(BTreeMap<String, String>);

impl Repositories {
    /// `chosen` comes from the settings.
    pub fn new(chosen: &BTreeMap<String, String>) -> Self {
        let chosen = chosen.iter();
        Self(
            chosen
                .map(|(program, repository)| (key(program), repository.clone()))
                .collect(),
        )
    }

    /// What the user has assigned.
    pub fn chosen(&self, program: &str) -> Option<&str> {
        self.0.get(&key(program)).map(String::as_str)
    }

    pub fn known(program: &str, publisher: &str) -> Option<&'static str> {
        KNOWN
            .iter()
            .find(|(name, by, _)| key(name) == key(program) && *by == publisher)
            .map(|(_, _, repository)| *repository)
    }

    /// For programs that have already been assigned to GitHub.
    pub fn of(&self, program: &str) -> Option<&str> {
        let by_name = || KNOWN.iter().find(|(name, _, _)| key(name) == key(program));
        self.chosen(program)
            .or_else(|| by_name().map(|(_, _, repository)| *repository))
    }
}

/// Names such as `Example 1.2.3 (x64)` change with every update.
pub fn key(program: &str) -> String {
    let is_version = |word: &str| {
        let word = word.trim_start_matches(['v', 'V']);
        word.starts_with(|c: char| c.is_ascii_digit()) && word.contains('.')
    };
    let words: Vec<&str> = program
        .split_whitespace()
        .filter(|word| !is_version(word))
        .collect();
    words.join(" ").to_lowercase()
}

/// Accepts `owner/name` and the address of any page of a repository.
pub fn parse_repository(text: &str) -> Option<String> {
    let text = text.trim();
    let path = text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"))
        .unwrap_or(text);
    let path = path.strip_prefix("www.").unwrap_or(path);
    let (path, is_address) = match path.strip_prefix("github.com/") {
        Some(path) => (path, true),
        None => (path, false),
    };
    let mut parts = path.trim_end_matches('/').split('/');
    let (owner, name) = (parts.next()?, parts.next()?);
    let name = name.strip_suffix(".git").unwrap_or(name);
    let is_name = |text: &str| {
        !text.is_empty()
            && !text.starts_with('.')
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    let is_complete = is_address || parts.next().is_none();
    (is_complete && is_name(owner) && is_name(name)).then(|| format!("{owner}/{name}"))
}

#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Asset {
    pub name: String,
    pub browser_download_url: String,
    /// Calculated by GitHub. Missing for files from before 2025.
    #[serde(default)]
    digest: Option<String>,
}

impl Asset {
    pub fn checksum(&self) -> Option<Checksum> {
        let hex = self.digest.as_deref()?.strip_prefix("sha256:")?;
        Checksum::parse(Algorithm::Sha256, hex)
    }
}

/// How a program was installed. The other way would install it a second time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Msi,
    Exe,
}

impl Format {
    /// Windows Installer registers programs by a number in braces.
    pub fn of_package(id: &str) -> Self {
        let name = id.rsplit('\\').next().unwrap_or_default();
        if name.starts_with('{') && name.ends_with('}') {
            Self::Msi
        } else {
            Self::Exe
        }
    }

    const fn suffix(self) -> &'static str {
        match self {
            Self::Msi => ".msi",
            Self::Exe => ".exe",
        }
    }
}

impl Release {
    /// The newest release. GitHub leaves out drafts and previews.
    pub fn latest(fetcher: &dyn TextFetcher, repository: &str) -> Result<Self, ReleaseError> {
        let url = format!("https://api.github.com/repos/{repository}/releases/latest");
        Ok(serde_json::from_str(&fetcher.fetch(&url)?)?)
    }

    /// The version in tags such as `v2.4.0` or `release-2.4.0`.
    pub fn version(&self) -> Option<&str> {
        let start = self.tag_name.find(|c: char| c.is_ascii_digit())?;
        Some(&self.tag_name[start..])
    }

    /// The installer for this PC in the format of the installed program.
    pub fn installer(&self, format: Format) -> Option<&Asset> {
        let has = |asset: &Asset, parts: &[&str]| {
            let name = asset.name.to_lowercase();
            parts.iter().any(|part| name.contains(part))
        };
        let fitting = || {
            self.assets.iter().filter(|asset| {
                asset.name.to_lowercase().ends_with(format.suffix()) && !has(asset, &FOREIGN)
            })
        };
        let named = |parts: &[&str]| fitting().find(|asset| has(asset, parts));
        fitting()
            .find(|asset| has(asset, &PREFERRED) && has(asset, &["setup", "install"]))
            .or_else(|| named(&["setup", "install"]))
            .or_else(|| named(&PREFERRED))
            .or_else(|| fitting().next())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ReleaseError {
    #[error(transparent)]
    Http(#[from] HttpError),
    #[error(transparent)]
    Answer(#[from] serde_json::Error),
}

impl ReleaseError {
    /// The repository is private, misspelled or has no release.
    pub fn is_missing(&self) -> bool {
        matches!(self, Self::Http(error) if error.is_missing())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub const RELEASE: &str = r#"{"tag_name":"v2.4.0","assets":[
        {"name":"SpiegelClient-2.4.0.dmg","browser_download_url":"https://github.com/a.dmg"},
        {"name":"SpiegelClient-2.4.0.msi","browser_download_url":"https://github.com/a.msi",
         "digest":"sha256:5dead9cd53a826c9494e930ac6720a15ff6db4ae6e6a36bb7aca1711bfdf209d"}]}"#;

    fn release(names: &[&str]) -> Release {
        let asset = |name: &&str| Asset {
            name: (*name).to_owned(),
            browser_download_url: String::new(),
            digest: None,
        };
        Release {
            tag_name: "1".to_owned(),
            assets: names.iter().map(asset).collect(),
        }
    }

    #[test]
    fn repositories_are_read_from_names_and_addresses() {
        for (text, expected) in [
            ("rustdesk/rustdesk", Some("rustdesk/rustdesk")),
            (
                " https://github.com/a-b/c.d/releases/tag/v1 ",
                Some("a-b/c.d"),
            ),
            ("github.com/a/b.git", Some("a/b")),
            ("https://example.com/a/b", None),
            ("a/b/c", None),
            ("a", None),
            ("a/b?x=1", None),
            ("../b", None),
        ] {
            assert_eq!(parse_repository(text).as_deref(), expected, "{text}");
        }
    }

    #[test]
    fn assignments_survive_an_update() {
        let chosen = BTreeMap::from([("YaUMW 0.99.1".to_owned(), "x/y".to_owned())]);
        let repositories = Repositories::new(&chosen);
        assert_eq!(repositories.of("YaUMW 1.0.0"), Some("x/y"));
        assert_eq!(repositories.of("RustDesk"), Some("rustdesk/rustdesk"));
        assert_eq!(repositories.chosen("RustDesk"), None);
        assert_eq!(Repositories::known("RustDesk", "Somebody"), None);
    }

    #[test]
    fn the_installer_fits_the_pc_and_the_installed_program() {
        let name = |release: &Release, format| {
            let asset = release.installer(format)?;
            Some(asset.name.clone())
        };
        let spiegel: Release = serde_json::from_str(RELEASE).unwrap();
        assert_eq!(spiegel.version(), Some("2.4.0"));
        let msi = spiegel.installer(Format::Msi).unwrap();
        assert!(msi.name.ends_with(".msi") && msi.checksum().is_some());
        assert_eq!(name(&spiegel, Format::Exe), None);
        let rustdesk = release(&[
            "rustdesk-1.5.5-aarch64.exe",
            "rustdesk-1.5.5-x86-sciter.exe",
            "rustdesk-1.5.5-x86_64.exe",
            "rustdesk-1.5.5-x86_64.msi",
        ]);
        let expected = Some("rustdesk-1.5.5-x86_64.exe".to_owned());
        assert_eq!(name(&rustdesk, Format::Exe), expected);
        let other = release(&["tool.exe", "tool-x64-Setup.exe", "tool-arm64-Setup.exe"]);
        let expected = Some("tool-x64-Setup.exe".to_owned());
        assert_eq!(name(&other, Format::Exe), expected);
    }

    #[test]
    fn numbers_in_braces_belong_to_windows_installer() {
        let msi = r"ARP\Machine\X64\{C9EAD488-317E-3AF1-BCA0-C0E2810D4528}";
        assert_eq!(Format::of_package(msi), Format::Msi);
        assert_eq!(Format::of_package(r"ARP\Machine\X64\RustDesk"), Format::Exe);
        let inno = r"ARP\User\X64\{B0FDA062}_is1";
        assert_eq!(Format::of_package(inno), Format::Exe);
    }
}
