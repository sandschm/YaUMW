//! Updates that only another program may install.

use std::ffi::OsStr;
use std::io;
use std::path::Path;

use yaumw_windows::shell;

use super::{InstallError, InstallOutcome, Installer, Step};
use crate::check::{CheckEntry, SourceKind};
use crate::fetch::FetchedFile;
use crate::tr;

/// Opens files and addresses like a double click.
pub trait Opener: Send + Sync {
    fn open(&self, target: &OsStr) -> io::Result<()>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemOpener;

impl Opener for SystemOpener {
    fn open(&self, target: &OsStr) -> io::Result<()> {
        shell::open(target).map_err(|error| io::Error::other(error.message()))
    }
}

/// Opens the launcher that keeps its own record of what it has installed.
pub struct LauncherHandover {
    launcher: SourceKind,
    target: String,
    opener: Box<dyn Opener>,
}

impl LauncherHandover {
    pub fn new(
        launcher: SourceKind,
        target: impl Into<String>,
        opener: impl Opener + 'static,
    ) -> Self {
        Self {
            launcher,
            target: target.into(),
            opener: Box::new(opener),
        }
    }
}

impl Installer for LauncherHandover {
    fn needs_files(&self) -> bool {
        false
    }

    fn needs_closed_program(&self) -> bool {
        false
    }

    fn install(
        &self,
        _: &CheckEntry,
        _: &[FetchedFile],
        _: &mut dyn FnMut(Step),
    ) -> Result<InstallOutcome, InstallError> {
        self.opener.open(self.target.as_ref())?;
        Ok(InstallOutcome::HandedOver {
            hint: tr!(
                "Please update in {}",
                "Bitte in {} aktualisieren",
                self.launcher
            ),
        })
    }
}

/// Starts the installer of a game. It asks the user where to install to.
pub struct GogInstaller(Box<dyn Opener>);

impl GogInstaller {
    pub fn new(opener: impl Opener + 'static) -> Self {
        Self(Box::new(opener))
    }
}

impl Installer for GogInstaller {
    fn needs_files(&self) -> bool {
        true
    }

    fn needs_closed_program(&self) -> bool {
        true
    }

    fn install(
        &self,
        _: &CheckEntry,
        files: &[FetchedFile],
        _: &mut dyn FnMut(Step),
    ) -> Result<InstallOutcome, InstallError> {
        let program = files
            .iter()
            .map(|file| file.path.as_path())
            .find(|path| is_program(path))
            .ok_or_else(|| {
                InstallError::NotPossible(tr!(
                    "The download contains no installer",
                    "Der Download enthält keinen Installer"
                ))
            })?;
        self.0.open(program.as_os_str())?;
        Ok(InstallOutcome::HandedOver {
            hint: tr!(
                "Please finish in the installer of the game",
                "Bitte im Installer des Spiels abschließen"
            ),
        })
    }
}

/// Large games come with additional `.bin` files.
fn is_program(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::super::testing::entry;
    use super::*;
    use crate::fetch::Proof;

    #[derive(Clone, Default)]
    struct RecordingOpener(Arc<Mutex<Vec<String>>>);

    impl Opener for RecordingOpener {
        fn open(&self, target: &OsStr) -> io::Result<()> {
            let target = target.to_string_lossy().into_owned();
            self.0.lock().unwrap().push(target);
            Ok(())
        }
    }

    #[test]
    fn launcher_is_opened_and_named() {
        let opener = RecordingOpener::default();
        let handover =
            LauncherHandover::new(SourceKind::Steam, "steam://open/downloads", opener.clone());
        let outcome = handover
            .install(&entry(SourceKind::Steam, "1"), &[], &mut |_| {})
            .unwrap();
        let hint = "Please update in Steam".to_owned();
        assert_eq!(outcome, InstallOutcome::HandedOver { hint });
        assert_eq!(*opener.0.lock().unwrap(), ["steam://open/downloads"]);
    }

    #[test]
    fn only_the_program_of_a_game_is_started() {
        let opener = RecordingOpener::default();
        let installer = GogInstaller::new(opener.clone());
        let file = |name: &str| FetchedFile {
            path: name.into(),
            proof: Proof::Checksum,
        };
        let entry = entry(SourceKind::Gog, "1/en");
        installer
            .install(
                &entry,
                &[file("setup-1.bin"), file("setup.EXE")],
                &mut |_| {},
            )
            .unwrap();
        assert_eq!(*opener.0.lock().unwrap(), ["setup.EXE"]);
        let result = installer.install(&entry, &[file("setup-1.bin")], &mut |_| {});
        assert!(matches!(result, Err(InstallError::NotPossible(_))));
    }
}
