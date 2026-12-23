//! Games of the Epic Games Launcher.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Deserialize;

use crate::account::epic::EpicClient;
use crate::account::{AccountError, Session};
use crate::check::{CheckEntry, CheckError, LauncherSource, Reason, SourceKind, UpdateStatus};

/// The newest version of each game that the user owns.
pub trait EpicLibrary: Send + Sync {
    /// Returns nothing if the user has not signed in.
    fn latest_versions(&self) -> Result<Option<HashMap<String, String>>, AccountError>;
}

pub struct SignedInLibrary {
    client: EpicClient,
    session: Arc<Session>,
}

impl SignedInLibrary {
    pub fn new(client: EpicClient, session: Arc<Session>) -> Self {
        Self { client, session }
    }
}

impl EpicLibrary for SignedInLibrary {
    fn latest_versions(&self) -> Result<Option<HashMap<String, String>>, AccountError> {
        if !self.session.is_signed_in()? {
            return Ok(None);
        }
        let token = self.session.access_token()?;
        self.client.latest_versions(&token).map(Some)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Manifest {
    display_name: String,
    app_name: String,
    app_version_string: String,
    install_location: PathBuf,
    /// Different from `app_name` for extensions.
    #[serde(default)]
    main_game_app_name: String,
}

impl Manifest {
    fn is_extension(&self) -> bool {
        !self.main_game_app_name.is_empty() && self.main_game_app_name != self.app_name
    }
}

pub struct EpicSource {
    manifests: Vec<Manifest>,
    library: Box<dyn EpicLibrary>,
}

impl EpicSource {
    /// `folder` contains a description of each installed game.
    pub fn new(folder: &Path, library: impl EpicLibrary + 'static) -> Self {
        let manifests = fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "item")
            })
            .filter_map(|path| serde_json::from_str(&fs::read_to_string(path).ok()?).ok())
            .collect();
        Self {
            manifests,
            library: Box::new(library),
        }
    }

    fn status(&self, game: &Manifest, latest: &HashMap<String, String>) -> UpdateStatus {
        let is_outdated = |manifest: &Manifest| {
            latest
                .get(&manifest.app_name)
                .is_some_and(|version| *version != manifest.app_version_string)
        };
        let Some(version) = latest.get(&game.app_name) else {
            return UpdateStatus::unknown(Reason::NotInEpicLibrary);
        };
        let has_outdated_extension = self
            .manifests
            .iter()
            .any(|other| other.main_game_app_name == game.app_name && is_outdated(other));
        if is_outdated(game) {
            UpdateStatus::Outdated {
                latest: Some(version.clone()),
                major: false,
            }
        } else if has_outdated_extension {
            UpdateStatus::Outdated {
                latest: None,
                major: false,
            }
        } else {
            UpdateStatus::UpToDate
        }
    }
}

impl LauncherSource for EpicSource {
    fn kind(&self) -> SourceKind {
        SourceKind::Epic
    }

    fn check(&self) -> (Vec<CheckEntry>, Option<CheckError>) {
        if self.manifests.is_empty() {
            return (Vec::new(), None);
        }
        let (latest, reason, error) = match self.library.latest_versions() {
            Ok(Some(latest)) => (Some(latest), Reason::NotInEpicLibrary, None),
            Ok(None) => (None, Reason::EpicSignInMissing, None),
            Err(error) => (None, Reason::SourceUnreachable, Some(error.into())),
        };
        let mut seen = HashSet::new();
        let entries = self
            .manifests
            .iter()
            .filter(|manifest| !manifest.is_extension() && seen.insert(&manifest.app_name))
            .map(|game| CheckEntry {
                name: game.display_name.clone(),
                source: SourceKind::Epic,
                package: Some(game.app_name.clone()),
                path: Some(game.install_location.components().collect()),
                installed: Some(game.app_version_string.clone()),
                status: match &latest {
                    Some(latest) => self.status(game, latest),
                    None => UpdateStatus::unknown(reason),
                },
            })
            .collect();
        (entries, error)
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::account::Service;

    struct FixedLibrary(Option<Vec<(&'static str, &'static str)>>);

    impl EpicLibrary for FixedLibrary {
        fn latest_versions(&self) -> Result<Option<HashMap<String, String>>, AccountError> {
            let owned =
                |(name, version): &(&str, &str)| ((*name).to_owned(), (*version).to_owned());
            Ok(self.0.as_ref().map(|all| all.iter().map(owned).collect()))
        }
    }

    struct BrokenLibrary;

    impl EpicLibrary for BrokenLibrary {
        fn latest_versions(&self) -> Result<Option<HashMap<String, String>>, AccountError> {
            Err(AccountError::Rejected(Service::Epic, 400))
        }
    }

    fn installed() -> TempDir {
        let folder = TempDir::new().unwrap();
        for (app, main) in [("game", "game"), ("extra", "game"), ("other", "other")] {
            let json = format!(
                r#"{{"DisplayName":"{app}","AppName":"{app}","AppVersionString":"1",
                    "InstallLocation":"D:\\Games/{app}","MainGameAppName":"{main}"}}"#
            );
            fs::write(folder.path().join(format!("{app}.item")), json).unwrap();
        }
        fs::write(folder.path().join("broken.item"), "{").unwrap();
        folder
    }

    fn statuses(library: impl EpicLibrary + 'static) -> (Vec<UpdateStatus>, bool) {
        let folder = installed();
        let (mut entries, error) = EpicSource::new(folder.path(), library).check();
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        let names: Vec<_> = entries.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(names, ["game", "other"]);
        let statuses = entries.into_iter().map(|entry| entry.status).collect();
        (statuses, error.is_some())
    }

    #[test]
    fn new_versions_and_extensions_are_found() {
        let outdated = |latest: Option<&str>| UpdateStatus::Outdated {
            latest: latest.map(str::to_owned),
            major: false,
        };
        let library = FixedLibrary(Some(vec![("game", "1"), ("extra", "2"), ("other", "2")]));
        let expected = vec![outdated(None), outdated(Some("2"))];
        assert_eq!(statuses(library), (expected, false));
        let library = FixedLibrary(Some(vec![("game", "1"), ("extra", "1")]));
        let expected = vec![
            UpdateStatus::UpToDate,
            UpdateStatus::unknown(Reason::NotInEpicLibrary),
        ];
        assert_eq!(statuses(library), (expected, false));
    }

    #[test]
    fn games_are_listed_without_a_working_sign_in() {
        let unknown = |reason| vec![UpdateStatus::unknown(reason); 2];
        let expected = (unknown(Reason::EpicSignInMissing), false);
        assert_eq!(statuses(FixedLibrary(None)), expected);
        let expected = (unknown(Reason::SourceUnreachable), true);
        assert_eq!(statuses(BrokenLibrary), expected);
    }
}
