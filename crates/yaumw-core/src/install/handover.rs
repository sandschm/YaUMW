//! Updates that only another program may install.

use std::ffi::OsStr;
use std::io;
use std::path::Path;

use yaumw_windows::shell;

use super::{InstallError, InstallOutcome, Installer, Step};
use crate::check::{CheckEntry, SourceKind};
use crate::fetch::FetchedFile;
use crate::sources::GogState;
use crate::tr;

/// Opens files and addresses like a double click.
pub trait Opener: Send + Sync {
    fn open(&self, target: &OsStr) -> io::Result<()>;
    /// Starts a program and waits until it has ended.
    fn run(&self, program: &OsStr) -> io::Result<()>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemOpener;

impl Opener for SystemOpener {
    fn open(&self, target: &OsStr) -> io::Result<()> {
        shell::open(target).map_err(|error| io::Error::other(error.message()))
    }

    fn run(&self, program: &OsStr) -> io::Result<()> {
        shell::run(program).map_err(|error| io::Error::other(error.message()))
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

    fn needs_closed_program(&self, _: &CheckEntry) -> bool {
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

/// Shows the download of a program that was never installed. Only the user knows
/// which files next to it are their own.
pub struct FolderHandover {
    opener: Box<dyn Opener>,
}

impl FolderHandover {
    pub fn new(opener: impl Opener + 'static) -> Self {
        Self {
            opener: Box::new(opener),
        }
    }
}

impl Installer for FolderHandover {
    fn needs_files(&self) -> bool {
        true
    }

    fn needs_closed_program(&self, _: &CheckEntry) -> bool {
        false
    }

    fn install(
        &self,
        entry: &CheckEntry,
        files: &[FetchedFile],
        _: &mut dyn FnMut(Step),
    ) -> Result<InstallOutcome, InstallError> {
        let folder = |path: &Path| path.parent().map(Path::to_owned).unwrap_or_default();
        if let Some(file) = files.first() {
            self.opener.open(folder(&file.path).as_os_str())?;
        }
        let place = entry.path.as_deref().map(folder).unwrap_or_default();
        Ok(InstallOutcome::HandedOver {
            hint: tr!(
                "Downloaded. Please replace the program in {} yourself",
                "Geladen. Bitte ersetze das Programm in {} selbst",
                place.display()
            ),
        })
    }
}

/// Starts the installer of a game. It asks the user where to install to.
pub struct GogInstaller {
    opener: Box<dyn Opener>,
    state: fn(&str) -> GogState,
}

impl GogInstaller {
    /// `state` looks up what is installed of a game.
    pub fn new(opener: impl Opener + 'static, state: fn(&str) -> GogState) -> Self {
        Self {
            opener: Box::new(opener),
            state,
        }
    }
}

impl Installer for GogInstaller {
    fn needs_files(&self) -> bool {
        true
    }

    fn needs_closed_program(&self, _: &CheckEntry) -> bool {
        true
    }

    fn install(
        &self,
        entry: &CheckEntry,
        files: &[FetchedFile],
        on_step: &mut dyn FnMut(Step),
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
        let package = entry.package.as_deref().unwrap_or_default();
        let before = (self.state)(package);
        on_step(Step::Installing);
        self.opener.run(program.as_os_str())?;
        on_step(Step::Verifying);
        let after = (self.state)(package);
        Ok(if after == before {
            InstallOutcome::Unconfirmed {
                hint: tr!(
                    "The installer was closed without a new version",
                    "Der Installer wurde ohne neue Version beendet"
                ),
            }
        } else {
            InstallOutcome::Installed {
                version: after.version,
                hint: None,
            }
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
    use std::sync::atomic::{AtomicU32, Ordering};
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
        fn run(&self, program: &OsStr) -> io::Result<()> {
            self.open(program)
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
        let installer = GogInstaller::new(opener.clone(), |_| GogState::default());
        let file = |name: &str| FetchedFile {
            path: name.into(),
            proof: Proof::Checksum,
        };
        let entry = entry(SourceKind::Gog, "1/en");
        let outcome = installer
            .install(
                &entry,
                &[file("setup-1.bin"), file("setup.EXE")],
                &mut |_| {},
            )
            .unwrap();
        assert_eq!(*opener.0.lock().unwrap(), ["setup.EXE"]);
        // The user has closed the installer.
        assert!(matches!(outcome, InstallOutcome::Unconfirmed { .. }));
        let result = installer.install(&entry, &[file("setup-1.bin")], &mut |_| {});
        assert!(matches!(result, Err(InstallError::NotPossible(_))));
    }

    #[test]
    fn games_count_as_installed_once_they_have_changed() {
        static QUESTIONS: AtomicU32 = AtomicU32::new(0);
        let state = |package: &str| {
            assert_eq!(package, "1/en");
            let version = QUESTIONS.fetch_add(1, Ordering::Relaxed) + 1;
            GogState {
                build: None,
                version: Some(version.to_string()),
            }
        };
        let installer = GogInstaller::new(RecordingOpener::default(), state);
        let file = FetchedFile {
            path: "setup.exe".into(),
            proof: Proof::Checksum,
        };
        let mut steps = Vec::new();
        let outcome = installer
            .install(&entry(SourceKind::Gog, "1/en"), &[file], &mut |step| {
                steps.push(step);
            })
            .unwrap();
        assert_eq!(steps, [Step::Installing, Step::Verifying]);
        let version = Some("2".to_owned());
        let hint = None;
        assert_eq!(outcome, InstallOutcome::Installed { version, hint });
    }

    #[test]
    fn own_programs_are_replaced_by_the_user() {
        let opener = RecordingOpener::default();
        let mut entry = entry(SourceKind::Folder, "Rufus.Rufus");
        entry.path = Some(r"C:\opt\rufus\rufus.exe".into());
        let file = FetchedFile {
            path: r"D:\Updates\Rufus-5.0\rufus-5.0.exe".into(),
            proof: Proof::CatalogChecksum,
        };
        let outcome = FolderHandover::new(opener.clone())
            .install(&entry, &[file], &mut |_| {})
            .unwrap();
        assert_eq!(*opener.0.lock().unwrap(), [r"D:\Updates\Rufus-5.0"]);
        let InstallOutcome::HandedOver { hint } = outcome else {
            panic!("{outcome:?}");
        };
        assert!(hint.contains(r"C:\opt\rufus yourself"), "{hint}");
    }
}
