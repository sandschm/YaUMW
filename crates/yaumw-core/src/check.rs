//! Assigns installed software to update sources and collects their answers.

use std::fmt;
use std::path::PathBuf;
use std::thread;

use serde::Serialize;
use thiserror::Error;

use crate::account::AccountError;
use crate::http::HttpError;
use crate::tr;
use crate::version;
use crate::winget::Package;

/// In the order in which the sources are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SourceKind {
    Winget,
    #[serde(rename = "github")]
    GitHub,
    Store,
    Steam,
    Epic,
    Gog,
    Ubisoft,
    JetBrainsToolbox,
    /// Programs without an installation, in folders chosen by the user.
    Folder,
    /// Parts that other programs need, such as .NET. They come from winget too.
    Component,
    None,
}

impl fmt::Display for SourceKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Winget => "winget".to_owned(),
            Self::GitHub => "GitHub".to_owned(),
            Self::Store => "Microsoft Store".to_owned(),
            Self::Steam => "Steam".to_owned(),
            Self::Epic => "Epic Games".to_owned(),
            Self::Gog => "GOG".to_owned(),
            Self::Ubisoft => "Ubisoft Connect".to_owned(),
            Self::JetBrainsToolbox => "JetBrains Toolbox".to_owned(),
            Self::Folder => tr!("Own folders", "Eigene Ordner"),
            Self::Component => tr!("Component", "Komponente"),
            Self::None => tr!("No source", "Ohne Quelle"),
        };
        formatter.pad(&text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum UpdateStatus {
    UpToDate,
    Outdated {
        /// Some sources only say that there is something new.
        latest: Option<String>,
        major: bool,
    },
    Unknown {
        reason: Reason,
    },
}

/// Why nothing can be said about updates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    NoSource,
    SourceUnreachable,
    NoInstalledVersion,
    UpdatedByLauncher,
    EpicSignInMissing,
    NotInEpicLibrary,
    NoSteamBuild,
    GogGameUnreadable,
    GogWithoutBuild,
    NoGitHubRelease,
    NotComparable,
}

impl fmt::Display for Reason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::NoSource => tr!("No update source known", "Keine Update-Quelle bekannt"),
            Self::SourceUnreachable => tr!("Source not reachable", "Quelle nicht erreichbar"),
            Self::NoInstalledVersion => tr!(
                "Does not state its installed version",
                "Nennt seine installierte Version nicht"
            ),
            Self::UpdatedByLauncher => tr!(
                "Its launcher updates it by itself",
                "Wird von seinem Launcher selbst aktualisiert"
            ),
            Self::EpicSignInMissing => tr!(
                "Checked after signing in to Epic Games",
                "Wird nach der Anmeldung bei Epic Games geprüft"
            ),
            Self::NotInEpicLibrary => tr!(
                "Not in the library of the signed-in account",
                "Nicht in der Bibliothek des angemeldeten Kontos"
            ),
            Self::NoSteamBuild => tr!(
                "Steam has no information about it yet",
                "Steam hat dazu noch keine Angaben"
            ),
            Self::NoGitHubRelease => tr!(
                "No public release found on GitHub",
                "Kein öffentliches Release auf GitHub gefunden"
            ),
            Self::NotComparable => tr!(
                "The versions cannot be compared",
                "Die Versionen lassen sich nicht vergleichen"
            ),
            Self::GogGameUnreadable => tr!("Game data not readable", "Spieldaten nicht lesbar"),
            Self::GogWithoutBuild => tr!(
                "GOG lists no build for Windows",
                "GOG nennt keinen Build für Windows"
            ),
        };
        formatter.write_str(&text)
    }
}

impl UpdateStatus {
    pub const fn unknown(reason: Reason) -> Self {
        Self::Unknown { reason }
    }

    /// What the catalogs of winget say about a program.
    pub(crate) fn from_catalog(package: &Package) -> Self {
        if package.latest.is_none() {
            Self::unknown(Reason::NoSource)
        } else if package.installed.is_none() {
            Self::unknown(Reason::NoInstalledVersion)
        } else if package.is_update_available {
            Self::outdated(package)
        } else {
            Self::UpToDate
        }
    }

    pub(crate) fn outdated(package: &Package) -> Self {
        let latest = package
            .latest
            .clone()
            .filter(|_| package.is_update_available);
        Self::Outdated {
            major: version::is_major_update(package.installed.as_deref(), latest.as_deref()),
            latest,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CheckEntry {
    pub name: String,
    pub source: SourceKind,
    /// How the source itself calls the software, e.g. the ID of winget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    /// Where the software is installed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
    pub installed: Option<String>,
    pub status: UpdateStatus,
}

impl CheckEntry {
    pub fn for_package(package: &Package, source: SourceKind, status: UpdateStatus) -> Self {
        Self {
            name: package.name.clone(),
            source,
            package: Some(package.id.clone()),
            path: package.location.clone(),
            installed: package.installed.clone(),
            status,
        }
    }
}

#[derive(Debug, Error)]
pub enum CheckError {
    #[error(transparent)]
    Http(#[from] HttpError),
    #[error(transparent)]
    Account(#[from] AccountError),
    #[error("{}", tr!("Unexpected answer: {}", "Unerwartete Antwort: {}", .0))]
    InvalidResponse(#[from] serde_json::Error),
    #[error("{0}")]
    Failed(String),
}

/// An update source for programs that winget has found.
pub trait AppSource: Send + Sync {
    fn kind(&self) -> SourceKind;
    /// Whether this source is responsible for the program.
    fn claims(&self, package: &Package) -> bool;
    /// Returns one status per program, in the same order.
    fn check(&self, packages: &[&Package]) -> Result<Vec<UpdateStatus>, CheckError>;
}

/// An update source that knows itself what it has installed.
pub trait LauncherSource: Send + Sync {
    fn kind(&self) -> SourceKind;
    /// Lists everything that is installed, even if checking it has failed.
    fn check(&self) -> (Vec<CheckEntry>, Option<CheckError>);
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub entries: Vec<CheckEntry>,
    pub warnings: Vec<String>,
}

/// Asks every source and never lets one failing source hide the others.
#[derive(Default)]
pub struct UpdateChecker {
    app_sources: Vec<Box<dyn AppSource>>,
    launchers: Vec<Box<dyn LauncherSource>>,
}

impl UpdateChecker {
    /// Adds a source. The first one that claims a program is responsible for it.
    #[must_use]
    pub fn with_apps(mut self, source: impl AppSource + 'static) -> Self {
        self.app_sources.push(Box::new(source));
        self
    }

    #[must_use]
    pub fn with_launcher(mut self, source: impl LauncherSource + 'static) -> Self {
        self.launchers.push(Box::new(source));
        self
    }

    pub fn run(&self, packages: &[Package]) -> Report {
        let (groups, orphans) = self.assign(packages);
        let mut report = Report {
            entries: orphans
                .into_iter()
                .map(|package| {
                    let status = UpdateStatus::unknown(Reason::NoSource);
                    CheckEntry::for_package(package, SourceKind::None, status)
                })
                .collect(),
            warnings: Vec::new(),
        };
        thread::scope(|scope| {
            let app_checks: Vec<_> = self
                .app_sources
                .iter()
                .zip(groups)
                .filter(|(_, group)| !group.is_empty())
                .map(|(source, group)| scope.spawn(move || check_apps(source.as_ref(), &group)))
                .collect();
            let launcher_checks: Vec<_> = self
                .launchers
                .iter()
                .map(|source| scope.spawn(move || check_launcher(source.as_ref())))
                .collect();
            for check in app_checks.into_iter().chain(launcher_checks) {
                match check.join() {
                    Ok((entries, warning)) => {
                        report.entries.extend(entries);
                        report.warnings.extend(warning);
                    }
                    Err(_) => report.warnings.push(tr!(
                        "One source stopped unexpectedly",
                        "Eine Quelle ist unerwartet abgebrochen"
                    )),
                }
            }
        });
        report
            .entries
            .sort_by_cached_key(|entry| (entry.source, entry.name.to_lowercase()));
        report
    }

    fn assign<'a>(&self, packages: &'a [Package]) -> (Vec<Vec<&'a Package>>, Vec<&'a Package>) {
        let mut groups = vec![Vec::new(); self.app_sources.len()];
        let mut orphans = Vec::new();
        for package in packages {
            match self
                .app_sources
                .iter()
                .position(|source| source.claims(package))
            {
                Some(index) => groups[index].push(package),
                None => orphans.push(package),
            }
        }
        (groups, orphans)
    }
}

type SourceResult = (Vec<CheckEntry>, Option<String>);

fn check_apps(source: &dyn AppSource, packages: &[&Package]) -> SourceResult {
    let kind = source.kind();
    let (statuses, warning) = match source.check(packages) {
        Ok(statuses) => (statuses, None),
        Err(error) => (Vec::new(), Some(format!("{kind}: {error}"))),
    };
    let missing = || UpdateStatus::unknown(Reason::SourceUnreachable);
    let entries = packages
        .iter()
        .zip(statuses.into_iter().chain(std::iter::repeat_with(missing)))
        .map(|(package, status)| CheckEntry::for_package(package, kind, status))
        .collect();
    (entries, warning)
}

fn check_launcher(source: &dyn LauncherSource) -> SourceResult {
    let (entries, error) = source.check();
    let warning = error.map(|error| format!("{}: {error}", source.kind()));
    (entries, warning)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeSource {
        kind: SourceKind,
        prefix: &'static str,
        works: bool,
    }

    impl AppSource for FakeSource {
        fn kind(&self) -> SourceKind {
            self.kind
        }
        fn claims(&self, package: &Package) -> bool {
            package.name.starts_with(self.prefix)
        }
        fn check(&self, packages: &[&Package]) -> Result<Vec<UpdateStatus>, CheckError> {
            if self.works {
                Ok(vec![UpdateStatus::UpToDate; packages.len()])
            } else {
                Err(CheckError::Failed("kaputt".to_owned()))
            }
        }
    }

    fn package(name: &str) -> Package {
        Package {
            name: name.to_owned(),
            ..Package::default()
        }
    }

    fn fake(kind: SourceKind, prefix: &'static str, works: bool) -> FakeSource {
        FakeSource {
            kind,
            prefix,
            works,
        }
    }

    #[test]
    fn first_responsible_source_wins_and_no_program_is_lost() {
        let checker = UpdateChecker::default()
            .with_apps(fake(SourceKind::Store, "ab", true))
            .with_apps(fake(SourceKind::Winget, "a", true));
        let report = checker.run(&[package("abc"), package("axx"), package("zzz")]);
        let sources: Vec<_> = report
            .entries
            .iter()
            .map(|entry| (entry.name.as_str(), entry.source))
            .collect();
        assert_eq!(
            sources,
            [
                ("axx", SourceKind::Winget),
                ("abc", SourceKind::Store),
                ("zzz", SourceKind::None)
            ]
        );
    }

    #[test]
    fn failing_source_is_reported_without_losing_its_programs() {
        let checker = UpdateChecker::default()
            .with_apps(fake(SourceKind::Winget, "a", false))
            .with_apps(fake(SourceKind::Store, "b", true));
        let report = checker.run(&[package("a"), package("b")]);
        assert_eq!(report.warnings, ["winget: kaputt"]);
        assert!(matches!(
            report.entries[0].status,
            UpdateStatus::Unknown { .. }
        ));
        assert_eq!(report.entries[1].status, UpdateStatus::UpToDate);
    }

    #[test]
    fn catalog_decides_about_updates() {
        let with = |installed: Option<&str>, latest: Option<&str>, is_update_available| {
            UpdateStatus::from_catalog(&Package {
                installed: installed.map(str::to_owned),
                latest: latest.map(str::to_owned),
                is_update_available,
                ..Package::default()
            })
        };
        let outdated = |latest: &str, major| UpdateStatus::Outdated {
            latest: Some(latest.to_owned()),
            major,
        };
        assert_eq!(with(Some("6.6"), Some("7.0"), true), outdated("7.0", true));
        assert_eq!(with(Some("6.6"), Some("6.7"), true), outdated("6.7", false));
        // The catalog can be behind if a program updates itself.
        assert_eq!(
            with(Some("9.1"), Some("9.0"), false),
            UpdateStatus::UpToDate
        );
        let unknown = UpdateStatus::unknown(Reason::NoInstalledVersion);
        assert_eq!(with(None, Some("2.1"), true), unknown);
        let unknown = UpdateStatus::unknown(Reason::NoSource);
        assert_eq!(with(Some("1"), None, false), unknown);
    }
}
