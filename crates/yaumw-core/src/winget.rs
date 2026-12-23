//! What YaUMW needs from the Windows Package Manager.

use std::path::Path;

use thiserror::Error;
use yaumw_windows::winget::{Refusal, Winget, WingetError};

pub use yaumw_windows::winget::{Installed, Package, Progress as WingetProgress};

use crate::tr;

/// Exit codes that installers and Windows use for a refused permission.
const CANCELLED: [u32; 3] = [1223, 1602, 0x8007_04C7];
const OTHER_INSTALLATION: u32 = 1618;

// From `winget error`.
const PACKAGE_IN_USE: u32 = 0x8A15_0101;
const INSTALLATION_IN_PROGRESS: u32 = 0x8A15_0102;
const FILE_IN_USE: u32 = 0x8A15_0103;
const DISK_FULL: u32 = 0x8A15_0105;
const RESTART_REQUIRED: u32 = 0x8A15_010A;
const CANCELLED_BY_USER: u32 = 0x8A15_010C;
const DOWNGRADE: u32 = 0x8A15_010E;
const IN_USE_BY_APPLICATION: u32 = 0x8A15_0111;

#[derive(Debug, Error)]
#[error("{0}")]
pub struct PackageError(String);

impl From<WingetError> for PackageError {
    fn from(error: WingetError) -> Self {
        Self(explain(&error))
    }
}

pub trait PackageManager: Send + Sync {
    fn installed(&self) -> Result<Vec<Package>, PackageError>;
    /// Looks a single program up again.
    fn find(&self, id: &str) -> Result<Package, PackageError>;
    fn upgrade(
        &self,
        id: &str,
        on_progress: &mut dyn FnMut(WingetProgress),
    ) -> Result<Installed, PackageError>;
    fn install_version(
        &self,
        id: &str,
        version: &str,
        on_progress: &mut dyn FnMut(WingetProgress),
    ) -> Result<Installed, PackageError>;
    fn offers_version(&self, id: &str, version: &str) -> Result<bool, PackageError>;
    fn download(
        &self,
        id: &str,
        folder: &Path,
        on_progress: &mut dyn FnMut(WingetProgress),
    ) -> Result<(), PackageError>;
}

/// Connects anew for every task, since winget may update itself in between.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemPackageManager;

impl PackageManager for SystemPackageManager {
    fn installed(&self) -> Result<Vec<Package>, PackageError> {
        Ok(Winget::connect()?.installed()?)
    }

    fn find(&self, id: &str) -> Result<Package, PackageError> {
        Ok(Winget::connect()?.find(id)?)
    }

    fn upgrade(
        &self,
        id: &str,
        on_progress: &mut dyn FnMut(WingetProgress),
    ) -> Result<Installed, PackageError> {
        Ok(Winget::connect()?.upgrade(id, on_progress)?)
    }

    fn install_version(
        &self,
        id: &str,
        version: &str,
        on_progress: &mut dyn FnMut(WingetProgress),
    ) -> Result<Installed, PackageError> {
        Ok(Winget::connect()?.install_version(id, version, on_progress)?)
    }

    fn offers_version(&self, id: &str, version: &str) -> Result<bool, PackageError> {
        Ok(Winget::connect()?.offers_version(id, version)?)
    }

    fn download(
        &self,
        id: &str,
        folder: &Path,
        on_progress: &mut dyn FnMut(WingetProgress),
    ) -> Result<(), PackageError> {
        Ok(Winget::connect()?.download(id, folder, on_progress)?)
    }
}

fn explain(error: &WingetError) -> String {
    match error {
        WingetError::NotInstalled => tr!(
            "winget is missing. Install the App Installer from the Microsoft Store",
            "winget fehlt. Installiere den App-Installer aus dem Microsoft Store"
        ),
        WingetError::UnknownPackage(id) => {
            tr!("winget does not know {id}", "winget kennt {id} nicht")
        }
        WingetError::UnknownVersion(version) => tr!(
            "winget no longer offers version {version}",
            "winget bietet Version {version} nicht mehr an"
        ),
        WingetError::Refused { reason, code } => explain_refusal(*reason, code.0.cast_unsigned()),
        WingetError::Windows(error) => tr!(
            "winget does not work: {error}",
            "winget funktioniert nicht: {error}"
        ),
    }
}

fn explain_refusal(reason: Refusal, code: u32) -> String {
    let exit_code = match reason {
        Refusal::InstallerFailed(exit_code) => exit_code,
        _ => 0,
    };
    if CANCELLED.contains(&exit_code) || CANCELLED.contains(&code) || code == CANCELLED_BY_USER {
        return tr!("Cancelled", "Abgebrochen");
    }
    if exit_code == OTHER_INSTALLATION {
        return explain_refusal(Refusal::Other(0), INSTALLATION_IN_PROGRESS);
    }
    match code {
        PACKAGE_IN_USE | FILE_IN_USE | IN_USE_BY_APPLICATION => {
            return tr!(
                "The program is still running. Close it and try again",
                "Das Programm läuft noch. Beende es und versuche es erneut"
            );
        }
        INSTALLATION_IN_PROGRESS => {
            return tr!(
                "Windows is already installing something else",
                "Windows installiert gerade etwas anderes"
            );
        }
        DISK_FULL => return tr!("The disk is full", "Der Speicherplatz reicht nicht"),
        RESTART_REQUIRED => {
            return tr!(
                "Windows has to restart first",
                "Windows muss erst neu gestartet werden"
            );
        }
        DOWNGRADE => {
            return tr!(
                "The installer refuses to go back to an older version",
                "Der Installer lehnt die Rückkehr zu einer älteren Version ab"
            );
        }
        _ => {}
    }
    match reason {
        Refusal::BlockedByPolicy => tr!(
            "Blocked by a policy of this PC",
            "Durch eine Richtlinie dieses PCs gesperrt"
        ),
        Refusal::CatalogUnavailable => tr!(
            "The winget catalog is not reachable",
            "Der winget-Katalog ist nicht erreichbar"
        ),
        Refusal::DownloadFailed => tr!(
            "Download failed or changed ({code:#010X})",
            "Download fehlgeschlagen oder verändert ({code:#010X})"
        ),
        Refusal::InstallerFailed(exit_code) => tr!(
            "The installer failed with code {exit_code}",
            "Der Installer ist mit Code {exit_code} fehlgeschlagen"
        ),
        Refusal::NoApplicableInstaller => tr!(
            "There is no installer that fits this installation",
            "Es gibt keinen Installer, der zu dieser Installation passt"
        ),
        // Agreeing is up to the user, so YaUMW does not do it.
        Refusal::AgreementsRequired => tr!(
            "Requires agreeing to a license, please update it in a terminal with winget",
            "Verlangt die Zustimmung zu einer Lizenz, bitte im Terminal mit winget aktualisieren"
        ),
        Refusal::Other(_) => tr!(
            "winget reports the error {code:#010X}",
            "winget meldet den Fehler {code:#010X}"
        ),
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use std::sync::Mutex;

    use super::*;

    /// Knows one older version and records what it is asked to do.
    #[derive(Default)]
    pub struct FakeManager {
        pub calls: Mutex<Vec<String>>,
        pub failure: Option<&'static str>,
        pub needs_restart: bool,
        /// What the programs claim to be after an installation, if it is not
        /// what was asked for.
        pub result: Option<&'static str>,
        /// The installed version changes only after some questions.
        pub delay: Mutex<u32>,
        pub version: Mutex<Option<String>>,
    }

    pub const OLD_VERSION: &str = "1.0";
    const NEW_VERSION: &str = "2.0";

    impl FakeManager {
        fn install(&self, version: &str) {
            let version = self.result.unwrap_or(version).to_owned();
            *self.version.lock().unwrap() = Some(version);
        }

        fn record(&self, call: String) -> Result<Installed, PackageError> {
            if let Ok(mut calls) = self.calls.lock() {
                calls.push(call);
            }
            match self.failure {
                Some(text) => Err(PackageError(text.to_owned())),
                None => Ok(Installed {
                    needs_restart: self.needs_restart,
                }),
            }
        }
    }

    impl PackageManager for FakeManager {
        fn installed(&self) -> Result<Vec<Package>, PackageError> {
            Ok(Vec::new())
        }

        fn find(&self, id: &str) -> Result<Package, PackageError> {
            let mut delay = self.delay.lock().unwrap();
            let version = self.version.lock().unwrap().clone();
            let installed = match version {
                Some(version) if *delay == 0 => version,
                _ => OLD_VERSION.to_owned(),
            };
            *delay = delay.saturating_sub(1);
            Ok(Package {
                id: id.to_owned(),
                is_update_available: installed != NEW_VERSION,
                installed: Some(installed),
                latest: Some(NEW_VERSION.to_owned()),
                ..Package::default()
            })
        }

        fn upgrade(
            &self,
            id: &str,
            on_progress: &mut dyn FnMut(WingetProgress),
        ) -> Result<Installed, PackageError> {
            on_progress(WingetProgress {
                received: 5,
                total: Some(10),
                is_installing: false,
            });
            self.install(NEW_VERSION);
            self.record(format!("upgrade {id}"))
        }

        fn install_version(
            &self,
            id: &str,
            version: &str,
            _: &mut dyn FnMut(WingetProgress),
        ) -> Result<Installed, PackageError> {
            self.install(version);
            self.record(format!("install {id} {version}"))
        }

        fn offers_version(&self, _: &str, version: &str) -> Result<bool, PackageError> {
            Ok(version == OLD_VERSION)
        }

        fn download(
            &self,
            id: &str,
            folder: &Path,
            _: &mut dyn FnMut(WingetProgress),
        ) -> Result<(), PackageError> {
            std::fs::write(folder.join("setup.exe"), "x")
                .map_err(|e| PackageError(e.to_string()))?;
            std::fs::write(folder.join("setup.yaml"), "x")
                .map_err(|e| PackageError(e.to_string()))?;
            self.record(format!("download {id}")).map(|_| ())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declined_permissions_are_no_failure_of_the_installer() {
        for (reason, code) in [
            (Refusal::InstallerFailed(1602), 0x8A15_0006),
            (Refusal::InstallerFailed(1223), 0x8A15_0006),
            (Refusal::Other(3), 0x8007_04C7),
            (Refusal::InstallerFailed(5), CANCELLED_BY_USER),
        ] {
            assert_eq!(explain_refusal(reason, code), "Cancelled");
        }
    }

    #[test]
    fn unknown_problems_show_their_code() {
        let text = explain_refusal(Refusal::InstallerFailed(42), 0x8A15_0006);
        assert!(text.contains("42"));
        let text = explain_refusal(Refusal::Other(3), 0x8A15_0001);
        assert!(text.contains("0x8A150001"), "{text}");
        let text = explain_refusal(Refusal::InstallerFailed(1618), 0x8A15_0006);
        assert!(text.contains("already installing"));
    }
}
