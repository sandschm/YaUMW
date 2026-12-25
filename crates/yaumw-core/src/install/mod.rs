//! Installs updates, or leads to the program that has to do it.

mod github;
mod handover;
mod running;
mod winget;

use std::io;

use thiserror::Error;

use crate::check::{CheckEntry, SourceKind};
use crate::download::Progress;
use crate::fetch::FetchedFile;
use crate::tr;
use crate::winget::PackageError;

pub use github::GitHubInstaller;
pub use handover::{FolderHandover, GogInstaller, LauncherHandover, Opener, SystemOpener};
pub use running::{RunningPrograms, SystemRunningPrograms, program_folder};
pub use winget::WingetInstaller;

#[derive(Debug, Error)]
pub enum InstallError {
    #[error("{0}")]
    NotPossible(String),
    #[error(transparent)]
    Package(#[from] PackageError),
    #[error("{}", tr!("File access failed: {}", "Dateizugriff fehlgeschlagen: {}", .0))]
    Io(#[from] io::Error),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallOutcome {
    /// Windows shows the new version.
    Installed {
        version: Option<String>,
        /// Something is left to know about it.
        hint: Option<String>,
    },
    /// The installer has finished, but Windows does not show the new version.
    Unconfirmed { hint: String },
    /// The user has to finish the update in another program.
    HandedOver { hint: String },
}

/// What an installation is doing right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Downloading(Progress),
    Installing,
    /// Asks Windows which version is there now.
    Verifying,
}

pub trait Installer {
    /// Whether the files have to be downloaded and verified before.
    fn needs_files(&self) -> bool;
    /// Whether the program must not run during the installation.
    fn needs_closed_program(&self, entry: &CheckEntry) -> bool;
    fn install(
        &self,
        entry: &CheckEntry,
        files: &[FetchedFile],
        on_step: &mut dyn FnMut(Step),
    ) -> Result<InstallOutcome, InstallError>;
}

/// Finds the right installer for each source.
#[derive(Default)]
pub struct UpdateInstaller(Vec<(SourceKind, Box<dyn Installer>)>);

impl UpdateInstaller {
    #[must_use]
    pub fn with(mut self, kind: SourceKind, installer: impl Installer + 'static) -> Self {
        self.0.push((kind, Box::new(installer)));
        self
    }

    pub fn for_source(&self, kind: SourceKind) -> Option<&dyn Installer> {
        self.0
            .iter()
            .find(|(source, _)| *source == kind)
            .map(|(_, installer)| installer.as_ref())
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use crate::check::{CheckEntry, SourceKind, UpdateStatus};

    pub fn entry(source: SourceKind, package: &str) -> CheckEntry {
        CheckEntry {
            name: "Demo".to_owned(),
            source,
            package: Some(package.to_owned()),
            path: None,
            installed: Some("1.0".to_owned()),
            status: UpdateStatus::Outdated {
                latest: Some("2.0".to_owned()),
                major: false,
            },
        }
    }
}
