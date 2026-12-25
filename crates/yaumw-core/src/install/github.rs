//! Runs installers from releases on GitHub.

use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use yaumw_windows::shell;

use super::{InstallError, InstallOutcome, Installer, Step};
use crate::check::{CheckEntry, UpdateStatus};
use crate::fetch::FetchedFile;
use crate::github::{self, Format};
use crate::sources::installed_version;
use crate::tr;
use crate::version;

/// Some installers go on in a second program after the first one has ended.
const PATIENCE: Duration = Duration::from_secs(60);
const POLL_INTERVAL: Duration = Duration::from_secs(1);
// Exit codes of Windows Installer.
const CANCELLED: [u32; 2] = [1602, 1223];
const RESTART_REQUIRED: [u32; 2] = [1641, 3010];

/// Starts an installer and waits for it. The condition ends the waiting early.
type Run = fn(&Path, &str, &mut dyn FnMut() -> bool) -> std::io::Result<Option<u32>>;

pub struct GitHubInstaller {
    run: Run,
    version: fn(&str) -> Option<String>,
    patience: Duration,
}

impl Default for GitHubInstaller {
    fn default() -> Self {
        Self {
            run: |program, arguments, is_done| {
                shell::run_until(program, arguments, is_done)
                    .map_err(|error| std::io::Error::other(error.message()))
            },
            version: installed_version,
            patience: PATIENCE,
        }
    }
}

impl GitHubInstaller {
    fn has_changed(&self, entry: &CheckEntry) -> Option<String> {
        let version = (self.version)(&github::key(&entry.name))?;
        (entry.installed.as_ref() != Some(&version)).then_some(version)
    }
}

impl Installer for GitHubInstaller {
    fn needs_files(&self) -> bool {
        true
    }

    /// Other installers know best how to end their program and its services.
    fn needs_closed_program(&self, entry: &CheckEntry) -> bool {
        format(entry) == Format::Msi
    }

    fn install(
        &self,
        entry: &CheckEntry,
        files: &[FetchedFile],
        on_step: &mut dyn FnMut(Step),
    ) -> Result<InstallOutcome, InstallError> {
        let file = files.first().ok_or_else(|| {
            InstallError::NotPossible(tr!(
                "The download contains no installer",
                "Der Download enthält keinen Installer"
            ))
        })?;
        if !file.proof.is_trusted() {
            return Err(InstallError::NotPossible(tr!(
                "GitHub gives no checksum and the file is not signed. If you trust it, start it \
                 yourself: {}",
                "GitHub nennt keine Prüfsumme und die Datei ist nicht signiert. Wenn du ihr \
                 vertraust, starte sie selbst: {}",
                file.path.display()
            )));
        }
        on_step(Step::Installing);
        let (program, arguments) = command(&file.path);
        // Windows Installer ends by itself and is not to be left alone before.
        let ends_itself = format(entry) == Format::Msi;
        let code = (self.run)(&program, &arguments, &mut || {
            !ends_itself && self.has_changed(entry).is_some()
        })?;
        let needs_restart = code.is_some_and(|code| RESTART_REQUIRED.contains(&code));
        match code {
            Some(code) if CANCELLED.contains(&code) => {
                return Err(InstallError::NotPossible(tr!("Cancelled", "Abgebrochen")));
            }
            // Only Windows Installer is known to use its codes like this.
            Some(code) if code != 0 && !needs_restart && format(entry) == Format::Msi => {
                return Err(InstallError::NotPossible(tr!(
                    "The installer failed with code {code}",
                    "Der Installer ist mit Code {code} fehlgeschlagen"
                )));
            }
            _ => {}
        }
        on_step(Step::Verifying);
        let start = Instant::now();
        let mut version = self.has_changed(entry);
        while version.is_none() && !needs_restart && start.elapsed() < self.patience {
            thread::sleep(POLL_INTERVAL.min(self.patience));
            version = self.has_changed(entry);
        }
        Ok(outcome(entry, version, needs_restart))
    }
}

fn outcome(entry: &CheckEntry, version: Option<String>, needs_restart: bool) -> InstallOutcome {
    let restart = tr!(
        "Windows has to be restarted to finish",
        "Zum Abschluss muss Windows neu gestartet werden"
    );
    let Some(version) = version else {
        return InstallOutcome::Unconfirmed {
            hint: if needs_restart {
                restart
            } else {
                tr!(
                    "The installer has ended, but Windows still shows the old version",
                    "Der Installer ist beendet, aber Windows zeigt weiter die alte Version"
                )
            },
        };
    };
    let expected = match &entry.status {
        UpdateStatus::Outdated { latest, .. } => latest.as_deref(),
        _ => None,
    };
    let is_older = expected.is_some_and(|expected| {
        version::is_newer(expected, &version).unwrap_or(expected != version)
    });
    let hint = if is_older {
        Some(tr!(
            "Windows shows version {version} instead of {}",
            "Windows zeigt Version {version} statt {}",
            expected.unwrap_or_default()
        ))
    } else {
        needs_restart.then_some(restart)
    };
    InstallOutcome::Installed {
        version: Some(version),
        hint,
    }
}

fn format(entry: &CheckEntry) -> Format {
    Format::of_package(entry.package.as_deref().unwrap_or_default())
}

/// Windows Installer only shows its progress. It asks for rights by itself.
fn command(file: &Path) -> (PathBuf, String) {
    let is_msi = file
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("msi"));
    if is_msi {
        let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        let arguments = format!("/i \"{}\" /passive /norestart", file.display());
        (
            PathBuf::from(windows).join(r"System32\msiexec.exe"),
            arguments,
        )
    } else {
        (file.to_owned(), String::new())
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::entry;
    use super::*;
    use crate::check::SourceKind;
    use crate::fetch::Proof;

    const MSI: &str = r"ARP\Machine\X64\{C9EAD488}";

    fn install(
        run: Run,
        version: fn(&str) -> Option<String>,
        proof: Proof,
    ) -> Result<InstallOutcome, InstallError> {
        let installer = GitHubInstaller {
            run,
            version,
            patience: Duration::ZERO,
        };
        let mut entry = entry(SourceKind::GitHub, MSI);
        entry.installed = Some("1.0.0".to_owned());
        entry.status = UpdateStatus::Outdated {
            latest: Some("2.4.0".to_owned()),
            major: true,
        };
        let file = FetchedFile {
            path: r"C:\New Folder\a.msi".into(),
            proof,
        };
        installer.install(&entry, &[file], &mut |_| {})
    }

    fn old(_: &str) -> Option<String> {
        Some("1.0.0".to_owned())
    }

    fn new(_: &str) -> Option<String> {
        Some("2.4.0".to_owned())
    }

    #[test]
    fn success_is_what_windows_shows() {
        let run: Run = |program, arguments, _| {
            assert!(program.ends_with("msiexec.exe"));
            let expected = r#"/i "C:\New Folder\a.msi" /passive /norestart"#;
            assert_eq!(arguments, expected);
            Ok(Some(0))
        };
        let expected = InstallOutcome::Installed {
            version: Some("2.4.0".to_owned()),
            hint: None,
        };
        assert_eq!(install(run, new, Proof::Checksum).unwrap(), expected);
        let outcome = install(run, old, Proof::Checksum).unwrap();
        assert!(matches!(outcome, InstallOutcome::Unconfirmed { .. }));
        let outcome = install(run, |_| Some("2.0".to_owned()), Proof::Checksum).unwrap();
        assert!(matches!(
            outcome,
            InstallOutcome::Installed { hint: Some(_), .. }
        ));
    }

    #[test]
    fn failures_and_restarts_are_told_apart() {
        let result = |run: Run| install(run, old, Proof::Checksum);
        let error = result(|_, _, _| Ok(Some(1602))).unwrap_err();
        assert_eq!(error.to_string(), "Cancelled");
        let error = result(|_, _, _| Ok(Some(1603))).unwrap_err();
        assert!(error.to_string().contains("1603"));
        let outcome = result(|_, _, _| Ok(Some(3010))).unwrap();
        assert!(
            matches!(outcome, InstallOutcome::Unconfirmed { hint } if hint.contains("restart"))
        );
    }

    #[test]
    fn unverified_files_are_never_started() {
        let run: Run = |_, _, _| panic!("must not be started");
        assert!(install(run, old, Proof::None).is_err());
    }
}
