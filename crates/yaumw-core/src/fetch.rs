//! Loads updates into a folder without installing them.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use thiserror::Error;
use yaumw_windows::signature;

use crate::account::gog::{GogClient, Installer};
use crate::account::{AccountError, Session};
use crate::check::{CheckEntry, Reason, SourceKind, UpdateStatus};
use crate::download::{
    ByteSource, DownloadError, DownloadRequest, Downloader, Progress, file_name_of, safe_name,
};
use crate::github::{Format, Release, Repositories};
use crate::http::TextFetcher;
use crate::tr;
use crate::winget::{PackageError, PackageManager};

const APPS_FOLDER: &str = "apps";
const GITHUB_FOLDER: &str = "github";
const GOG_FOLDER: &str = "gog";
/// Files that must not be installed end up here.
const REJECTED_FOLDER: &str = "rejected";
const FALLBACK_LANGUAGE: &str = "en";
/// Part of the name in the certificate of GOG.
const GOG_PUBLISHER: &str = "GOG";

#[derive(Debug, Error)]
pub enum FetchError {
    #[error("{0}")]
    NotAvailable(String),
    #[error(transparent)]
    Account(#[from] AccountError),
    #[error(transparent)]
    Download(#[from] DownloadError),
    #[error(transparent)]
    Package(#[from] PackageError),
    #[error("{}", tr!("File access failed: {}", "Dateizugriff fehlgeschlagen: {}", .0))]
    Io(#[from] io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proof {
    /// winget compared the file with the checksum in its catalog.
    CatalogChecksum,
    /// Signed by the publisher, and Windows trusts the certificate.
    Signature,
    /// Matches the checksum on the website of the publisher.
    Checksum,
    /// Nothing speaks against the file, but nothing proves its origin either.
    None,
    /// Signed by somebody else. Must not be installed.
    ForeignSignature,
}

impl Proof {
    pub fn is_trusted(self) -> bool {
        !matches!(self, Self::None | Self::ForeignSignature)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedFile {
    pub path: PathBuf,
    pub proof: Proof,
}

/// Knows how to get the files of an update.
pub trait FileSource {
    fn supports(&self, source: SourceKind) -> bool;
    fn fetch(
        &self,
        entry: &CheckEntry,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<Vec<FetchedFile>, FetchError>;
}

/// Finds the right way for each source.
#[derive(Default)]
pub struct UpdateFetcher(Vec<Box<dyn FileSource>>);

impl UpdateFetcher {
    #[must_use]
    pub fn with(mut self, source: impl FileSource + 'static) -> Self {
        self.0.push(Box::new(source));
        self
    }

    pub fn supports(&self, kind: SourceKind) -> bool {
        self.0.iter().any(|source| source.supports(kind))
    }

    pub fn fetch(
        &self,
        entry: &CheckEntry,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<Vec<FetchedFile>, FetchError> {
        self.0
            .iter()
            .find(|source| source.supports(entry.source))
            .ok_or_else(|| {
                FetchError::NotAvailable(tr!(
                    "{}: downloading to the folder is not possible",
                    "{}: ein Download in den Ordner ist nicht möglich",
                    entry.source
                ))
            })?
            .fetch(entry, on_progress)
    }
}

fn package(entry: &CheckEntry) -> Result<&str, FetchError> {
    entry.package.as_deref().ok_or_else(|| {
        FetchError::NotAvailable(tr!(
            "No download is known for {}",
            "Für {} ist kein Download bekannt",
            entry.name
        ))
    })
}

/// Lets winget download its installers.
pub struct WingetFiles {
    manager: Arc<dyn PackageManager>,
    directory: PathBuf,
}

impl WingetFiles {
    pub fn new(manager: Arc<dyn PackageManager>, directory: impl Into<PathBuf>) -> Self {
        Self {
            manager,
            directory: directory.into(),
        }
    }
}

impl FileSource for WingetFiles {
    fn supports(&self, source: SourceKind) -> bool {
        matches!(
            source,
            SourceKind::Winget | SourceKind::Component | SourceKind::Folder
        )
    }

    fn fetch(
        &self,
        entry: &CheckEntry,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<Vec<FetchedFile>, FetchError> {
        let id = package(entry)?;
        let version = match &entry.status {
            UpdateStatus::Outdated {
                latest: Some(latest),
                ..
            } => latest,
            _ => entry.installed.as_deref().unwrap_or_default(),
        };
        let folder = self
            .directory
            .join(APPS_FOLDER)
            .join(safe_name(&format!("{id}-{version}")));
        fs::create_dir_all(&folder)?;
        self.manager.download(id, &folder, &mut |progress| {
            on_progress(Progress {
                received: progress.received,
                total: progress.total,
            });
        })?;
        let mut files = Vec::new();
        for file in fs::read_dir(&folder)? {
            let path = file?.path();
            // winget puts its description next to the installer.
            let is_description = path
                .extension()
                .is_some_and(|extension| extension == "yaml");
            if path.is_file() && !is_description {
                files.push(FetchedFile {
                    path,
                    proof: Proof::CatalogChecksum,
                });
            }
        }
        Ok(files)
    }
}

/// Offline installers from the GOG library of the user.
pub struct GogFiles<S> {
    client: GogClient,
    session: Arc<Session>,
    downloader: Downloader<S>,
}

impl<S: ByteSource> GogFiles<S> {
    pub fn new(client: GogClient, session: Arc<Session>, downloader: Downloader<S>) -> Self {
        Self {
            client,
            session,
            downloader,
        }
    }

    fn locate(&self, entry: &CheckEntry) -> Result<Vec<DownloadRequest>, FetchError> {
        let (id, language) = split_package(package(entry)?).ok_or_else(|| {
            FetchError::NotAvailable(tr!(
                "The GOG number of the game is unknown",
                "Die Spielnummer von GOG ist unbekannt"
            ))
        })?;
        let installer = choose(self.client.windows_installers(id)?, language).ok_or_else(|| {
            FetchError::NotAvailable(tr!(
                "GOG offers no installer for Windows",
                "GOG bietet keinen Installer für Windows an"
            ))
        })?;
        let access_token = self.session.access_token()?;
        installer
            .files
            .iter()
            .map(|file| {
                let download = self.client.resolve(file, &access_token)?;
                let name = file_name_of(&download.url).ok_or_else(|| {
                    FetchError::NotAvailable(tr!(
                        "GOG gives no file name",
                        "GOG nennt keinen Dateinamen"
                    ))
                })?;
                Ok(DownloadRequest {
                    checksum: self.client.checksum(&download)?,
                    url: download.url,
                    file_name: name,
                    folder: GOG_FOLDER,
                })
            })
            .collect()
    }
}

impl<S: ByteSource> FileSource for GogFiles<S> {
    fn supports(&self, source: SourceKind) -> bool {
        source == SourceKind::Gog
    }

    fn fetch(
        &self,
        entry: &CheckEntry,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<Vec<FetchedFile>, FetchError> {
        self.locate(entry)?
            .iter()
            .map(|request| {
                let path = self.downloader.fetch(request, on_progress)?;
                mark_as_downloaded(&path);
                let signer = signature::trusted_signer(&path);
                let proof = prove(signer.as_deref(), request.checksum.is_some());
                if proof == Proof::ForeignSignature {
                    let path = set_aside(self.downloader.directory(), &path)?;
                    return Ok(FetchedFile { path, proof });
                }
                Ok(FetchedFile { path, proof })
            })
            .collect()
    }
}

/// The large parts of an installer have no signature, only the program has.
fn prove(signer: Option<&str>, has_checksum: bool) -> Proof {
    match signer {
        Some(name) if name.split(' ').any(|word| word == GOG_PUBLISHER) => Proof::Signature,
        Some(_) => Proof::ForeignSignature,
        None if has_checksum => Proof::Checksum,
        None => Proof::None,
    }
}

/// Installers from releases on GitHub.
pub struct GitHubFiles<S> {
    repositories: Repositories,
    fetcher: Arc<dyn TextFetcher>,
    downloader: Downloader<S>,
}

impl<S: ByteSource> GitHubFiles<S> {
    pub fn new(
        repositories: Repositories,
        fetcher: Arc<dyn TextFetcher>,
        downloader: Downloader<S>,
    ) -> Self {
        Self {
            repositories,
            fetcher,
            downloader,
        }
    }
}

impl<S: ByteSource> FileSource for GitHubFiles<S> {
    fn supports(&self, source: SourceKind) -> bool {
        source == SourceKind::GitHub
    }

    fn fetch(
        &self,
        entry: &CheckEntry,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<Vec<FetchedFile>, FetchError> {
        let repository = self.repositories.of(&entry.name).ok_or_else(|| {
            FetchError::NotAvailable(tr!(
                "No download is known for {}",
                "Für {} ist kein Download bekannt",
                entry.name
            ))
        })?;
        let release = Release::latest(self.fetcher.as_ref(), repository).map_err(|error| {
            FetchError::NotAvailable(if error.is_missing() {
                format!("{}: {repository}", Reason::NoGitHubRelease)
            } else {
                error.to_string()
            })
        })?;
        let format = Format::of_package(entry.package.as_deref().unwrap_or_default());
        let asset = release.installer(format).ok_or_else(|| {
            FetchError::NotAvailable(tr!(
                "The release contains no installer that fits, see https://github.com/{repository}",
                "Das Release enthält keinen passenden Installer, siehe \
                 https://github.com/{repository}"
            ))
        })?;
        let request = DownloadRequest {
            url: asset.browser_download_url.clone(),
            file_name: safe_name(&asset.name),
            folder: GITHUB_FOLDER,
            checksum: asset.checksum(),
        };
        let path = self.downloader.fetch(&request, on_progress)?;
        mark_as_downloaded(&path);
        let proof = if request.checksum.is_some() {
            Proof::Checksum
        } else if signature::trusted_signer(&path).is_some() {
            Proof::Signature
        } else {
            Proof::None
        };
        Ok(vec![FetchedFile { path, proof }])
    }
}

fn set_aside(directory: &Path, file: &Path) -> io::Result<PathBuf> {
    let folder = directory.join(REJECTED_FOLDER);
    fs::create_dir_all(&folder)?;
    let target = folder.join(file.file_name().unwrap_or_default());
    fs::rename(file, &target)?;
    Ok(target)
}

/// Sets the same mark as a browser, so that Windows checks the file again when
/// it is opened.
fn mark_as_downloaded(file: &Path) {
    let mut stream = file.as_os_str().to_owned();
    stream.push(":Zone.Identifier");
    // Drives without NTFS have no such marks, which is no reason to give up.
    let _ = fs::write(stream, "[ZoneTransfer]\r\nZoneId=3\r\n");
}

/// Splits e.g. `1207658696/de`.
fn split_package(package: &str) -> Option<(u64, &str)> {
    let (id, language) = package.split_once('/')?;
    Some((id.parse().ok()?, language))
}

fn choose(installers: Vec<Installer>, language: &str) -> Option<Installer> {
    let position = |wanted: &str| {
        installers
            .iter()
            .position(|installer| installer.language == wanted)
    };
    let index = position(language)
        .or_else(|| position(FALLBACK_LANGUAGE))
        .or_else(|| (!installers.is_empty()).then_some(0))?;
    installers.into_iter().nth(index)
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::install::testing::entry;
    use crate::winget::testing::FakeManager;

    fn installers(languages: &[&str]) -> Vec<Installer> {
        languages
            .iter()
            .map(|language| {
                let json = format!(
                    r#"{{"name":"x","os":"windows","language":"{language}","version":null,"files":[]}}"#
                );
                serde_json::from_str(&json).unwrap()
            })
            .collect()
    }

    #[test]
    fn installed_language_is_preferred() {
        let chosen = |available: &[&str], wanted| {
            choose(installers(available), wanted).map(|installer| installer.language)
        };
        assert_eq!(chosen(&["en", "de"], "de").as_deref(), Some("de"));
        assert_eq!(chosen(&["fr", "en"], "de").as_deref(), Some("en"));
        assert_eq!(chosen(&["fr"], "de").as_deref(), Some("fr"));
        assert_eq!(chosen(&[], "de"), None);
    }

    #[test]
    fn package_names_are_split() {
        assert_eq!(split_package("1207658696/de"), Some((1_207_658_696, "de")));
        assert_eq!(split_package("abc/de"), None);
        assert_eq!(split_package("1207658696"), None);
    }

    #[test]
    fn foreign_signatures_are_never_trusted() {
        for (signer, has_checksum, expected) in [
            (Some("GOG Sp. z o.o."), false, Proof::Signature),
            (Some("GOGX Ltd"), true, Proof::ForeignSignature),
            (None, true, Proof::Checksum),
            (None, false, Proof::None),
        ] {
            let proof = prove(signer, has_checksum);
            assert_eq!(proof, expected);
            let is_trusted = matches!(expected, Proof::Signature | Proof::Checksum);
            assert_eq!(proof.is_trusted(), is_trusted);
        }
    }

    #[test]
    fn installers_get_a_folder_of_their_own() {
        let folder = TempDir::new().unwrap();
        let fetcher = UpdateFetcher::default().with(WingetFiles::new(
            Arc::new(FakeManager::default()),
            folder.path(),
        ));
        let files = fetcher
            .fetch(&entry(SourceKind::Winget, "A.B"), &mut |_| {})
            .unwrap();
        let expected = FetchedFile {
            path: folder.path().join(r"apps\A.B-2.0\setup.exe"),
            proof: Proof::CatalogChecksum,
        };
        assert_eq!(files, [expected]);
        assert!(!fetcher.supports(SourceKind::Steam));
        let error = fetcher
            .fetch(&entry(SourceKind::Steam, "1"), &mut |_| {})
            .unwrap_err();
        assert!(error.to_string().starts_with("Steam"));
    }

    #[test]
    fn downloads_carry_the_mark_of_the_web() {
        let folder = TempDir::new().unwrap();
        let file = folder.path().join("setup.exe");
        fs::write(&file, "x").unwrap();
        mark_as_downloaded(&file);
        let mark = fs::read_to_string(folder.path().join("setup.exe:Zone.Identifier")).unwrap();
        assert!(mark.contains("ZoneId=3"));
        assert_eq!(fs::read_to_string(&file).unwrap(), "x");
    }
}
