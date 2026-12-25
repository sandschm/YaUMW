//! Lets winget install an update or an older version.

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::{InstallError, InstallOutcome, Installer, Step};
use crate::check::{CheckEntry, UpdateStatus};
use crate::download::Progress;
use crate::fetch::FetchedFile;
use crate::history::{Change, History};
use crate::tr;
use crate::winget::{Installed, PackageManager, WingetProgress};

/// Some installers report success while they are still at work.
const PATIENCE: Duration = Duration::from_secs(30);
const POLL_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Clone)]
pub struct WingetInstaller {
    manager: Arc<dyn PackageManager>,
    history: History,
    patience: Duration,
}

impl WingetInstaller {
    pub fn new(manager: Arc<dyn PackageManager>, history: History) -> Self {
        Self {
            manager,
            history,
            patience: PATIENCE,
        }
    }

    /// Installs the version from before a change again, if winget still offers
    /// it.
    pub fn restore(
        &self,
        change: &Change,
        on_step: &mut dyn FnMut(Step),
    ) -> Result<InstallOutcome, InstallError> {
        let version = change.previous().ok_or_else(|| {
            InstallError::NotPossible(tr!(
                "The previous version is unknown",
                "Die vorherige Version ist unbekannt"
            ))
        })?;
        if !self.manager.offers_version(&change.package, version)? {
            return Err(InstallError::NotPossible(tr!(
                "winget no longer offers version {version}",
                "winget bietet Version {version} nicht mehr an"
            )));
        }
        let installed =
            self.manager
                .install_version(&change.package, version, &mut |progress| {
                    on_step(step(progress));
                })?;
        Ok(self.finish(
            installed,
            Change {
                from: change.to.clone(),
                to: Some(version.to_owned()),
                time: now(),
                ..change.clone()
            },
            on_step,
        ))
    }

    /// The installer has reported success. Now Windows has to show it. Nothing
    /// here is an error, since the program may well have changed.
    fn finish(
        &self,
        installed: Installed,
        mut change: Change,
        on_step: &mut dyn FnMut(Step),
    ) -> InstallOutcome {
        on_step(Step::Verifying);
        let patience = if installed.needs_restart {
            Duration::ZERO
        } else {
            self.patience
        };
        let finding = self.verify(&change, patience);
        let mut hints = Vec::new();
        let mut is_confirmed = false;
        match &finding {
            Finding::Expected(_) => is_confirmed = true,
            Finding::Different(version) => {
                is_confirmed = true;
                if let Some(expected) = &change.to {
                    hints.push(tr!(
                        "Windows shows version {version} instead of {expected}",
                        "Windows zeigt Version {version} statt {expected}"
                    ));
                }
            }
            Finding::Unchanged(_) if installed.needs_restart => {}
            Finding::Unchanged(version) => hints.push(tr!(
                "The installer reports success, but Windows still shows version {version}",
                "Der Installer meldet Erfolg, aber Windows zeigt weiter Version {version}"
            )),
            Finding::Unknown(reason) => hints.push(tr!(
                "The result could not be verified: {reason}",
                "Das Ergebnis ließ sich nicht prüfen: {reason}"
            )),
        }
        if installed.needs_restart {
            hints.push(tr!(
                "Windows has to be restarted to finish",
                "Zum Abschluss muss Windows neu gestartet werden"
            ));
        }
        let is_in_place = is_confirmed || installed.needs_restart;
        let version = finding.version();
        if is_confirmed && version.is_some() {
            change.to.clone_from(&version);
        }
        // Without a change there is nothing to go back to.
        if (is_in_place || matches!(finding, Finding::Unknown(_)))
            && let Err(error) = self.history.record(&change)
        {
            hints.push(tr!(
                "Not added to the history: {error}",
                "Nicht im Verlauf vermerkt: {error}"
            ));
        }
        let hint = hints.join(". ");
        if is_confirmed {
            InstallOutcome::Installed {
                version,
                hint: Some(hint).filter(|hint| !hint.is_empty()),
            }
        } else {
            InstallOutcome::Unconfirmed { hint }
        }
    }

    fn verify(&self, change: &Change, patience: Duration) -> Finding {
        let start = Instant::now();
        loop {
            let finding = match self.manager.find(&change.package) {
                Ok(package) => judge(change, package.installed, package.is_update_available),
                Err(error) => Finding::Unknown(error.to_string()),
            };
            // Between the old and the new version there may be none at all.
            let is_settled = matches!(finding, Finding::Expected(_) | Finding::Different(_));
            if is_settled || start.elapsed() >= patience {
                return finding;
            }
            thread::sleep(POLL_INTERVAL.min(patience));
        }
    }
}

impl Installer for WingetInstaller {
    fn needs_files(&self) -> bool {
        false
    }

    fn needs_closed_program(&self, _: &CheckEntry) -> bool {
        true
    }

    fn install(
        &self,
        entry: &CheckEntry,
        _: &[FetchedFile],
        on_step: &mut dyn FnMut(Step),
    ) -> Result<InstallOutcome, InstallError> {
        let id = entry.package.as_deref().unwrap_or_default();
        let installed = self
            .manager
            .upgrade(id, &mut |progress| on_step(step(progress)))?;
        let to = match &entry.status {
            UpdateStatus::Outdated { latest, .. } => latest.clone(),
            _ => None,
        };
        Ok(self.finish(
            installed,
            Change {
                name: entry.name.clone(),
                package: id.to_owned(),
                path: entry.path.clone(),
                from: entry.installed.clone(),
                to,
                time: now(),
            },
            on_step,
        ))
    }
}

/// What Windows says about a program after its installer has finished.
#[derive(Debug, PartialEq, Eq)]
enum Finding {
    Expected(Option<String>),
    /// Not quite what was asked for, but not the old version either.
    Different(String),
    Unchanged(String),
    Unknown(String),
}

impl Finding {
    fn version(&self) -> Option<String> {
        match self {
            Self::Expected(version) => version.clone(),
            Self::Different(version) | Self::Unchanged(version) => Some(version.clone()),
            Self::Unknown(_) => None,
        }
    }
}

fn judge(change: &Change, installed: Option<String>, is_update_available: bool) -> Finding {
    if installed.is_some() && installed == change.to {
        return Finding::Expected(installed);
    }
    match installed {
        Some(version) if change.from.as_ref() == Some(&version) => Finding::Unchanged(version),
        // Installers often register a version that looks different from the
        // one in the catalog. winget knows how to compare them.
        Some(version) if !is_update_available => Finding::Expected(Some(version)),
        Some(version) => Finding::Different(version),
        None => Finding::Unknown(tr!(
            "Windows shows no version",
            "Windows zeigt keine Version"
        )),
    }
}

fn step(progress: WingetProgress) -> Step {
    if progress.is_installing {
        Step::Installing
    } else {
        Step::Downloading(Progress {
            received: progress.received,
            total: progress.total,
        })
    }
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|time| i64::try_from(time.as_secs()).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::super::testing::entry;
    use super::*;
    use crate::check::SourceKind;
    use crate::winget::testing::FakeManager;

    fn installer(manager: FakeManager) -> (WingetInstaller, Arc<FakeManager>, TempDir) {
        let folder = TempDir::new().unwrap();
        let manager = Arc::new(manager);
        let history = History::new(folder.path().join("history.jsonl"));
        let installer = WingetInstaller {
            patience: Duration::from_millis(50),
            ..WingetInstaller::new(manager.clone(), history)
        };
        (installer, manager, folder)
    }

    #[test]
    fn updates_are_remembered_and_can_be_undone() {
        let (installer, manager, _folder) = installer(FakeManager::default());
        let mut steps = Vec::new();
        let outcome = installer
            .install(&entry(SourceKind::Winget, "A.B"), &[], &mut |step| {
                steps.push(step);
            })
            .unwrap();
        assert_eq!(outcome, installed("2.0"));
        assert!(matches!(steps[..], [Step::Downloading(_), Step::Verifying]));

        let changes = installer.history.changes().unwrap();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].previous(), Some("1.0"));
        let outcome = installer.restore(&changes[0], &mut |_| {}).unwrap();
        assert_eq!(outcome, installed("1.0"));
        assert_eq!(
            *manager.calls.lock().unwrap(),
            ["upgrade A.B", "install A.B 1.0"]
        );
        let newest = &installer.history.changes().unwrap()[0];
        assert_eq!(newest.from.as_deref(), Some("2.0"));
        assert_eq!(newest.to.as_deref(), Some("1.0"));
        // Version 2.0 is not offered by the fake catalog.
        let result = installer.restore(newest, &mut |_| {});
        assert!(matches!(result, Err(InstallError::NotPossible(_))));
    }

    #[test]
    fn failures_leave_no_trace_in_the_history() {
        let (installer, _, _folder) = installer(FakeManager {
            failure: Some("kaputt"),
            ..FakeManager::default()
        });
        let result = installer.install(&entry(SourceKind::Winget, "A.B"), &[], &mut |_| {});
        assert_eq!(result.unwrap_err().to_string(), "kaputt");
        assert!(installer.history.changes().unwrap().is_empty());
    }

    #[test]
    fn necessary_restarts_are_mentioned() {
        let (installer, _, _folder) = installer(FakeManager {
            needs_restart: true,
            ..FakeManager::default()
        });
        let outcome = installer.install(&entry(SourceKind::Winget, "A.B"), &[], &mut |_| {});
        assert!(matches!(
            outcome,
            Ok(InstallOutcome::Installed { hint: Some(_), .. })
        ));
    }

    fn installed(version: &str) -> InstallOutcome {
        InstallOutcome::Installed {
            version: Some(version.to_owned()),
            hint: None,
        }
    }

    #[test]
    fn slow_installers_get_some_time() {
        let (installer, _, _folder) = installer(FakeManager {
            delay: 1.into(),
            ..FakeManager::default()
        });
        let outcome = installer.install(&entry(SourceKind::Winget, "A.B"), &[], &mut |_| {});
        assert_eq!(outcome.unwrap(), installed("2.0"));
    }

    #[test]
    fn success_without_a_new_version_is_not_believed() {
        for needs_restart in [false, true] {
            let (installer, _, _folder) = installer(FakeManager {
                result: Some("1.0"),
                needs_restart,
                ..FakeManager::default()
            });
            let outcome = installer.install(&entry(SourceKind::Winget, "A.B"), &[], &mut |_| {});
            let Ok(InstallOutcome::Unconfirmed { hint }) = outcome else {
                panic!("{outcome:?}");
            };
            assert_eq!(hint.contains("restarted"), needs_restart, "{hint}");
            // After a restart the new version may well be there.
            let changes = installer.history.changes().unwrap();
            assert_eq!(changes.len(), usize::from(needs_restart));
        }
    }

    #[test]
    fn unexpected_versions_are_named() {
        let (installer, _, _folder) = installer(FakeManager {
            result: Some("1.9"),
            ..FakeManager::default()
        });
        let outcome = installer.install(&entry(SourceKind::Winget, "A.B"), &[], &mut |_| {});
        let Ok(InstallOutcome::Installed { version, hint }) = outcome else {
            panic!("{outcome:?}");
        };
        assert_eq!(version.as_deref(), Some("1.9"));
        assert!(hint.unwrap().contains("instead of 2.0"));
        let changes = installer.history.changes().unwrap();
        assert_eq!(changes[0].to.as_deref(), Some("1.9"));
    }

    #[test]
    fn other_spellings_of_the_new_version_are_fine() {
        let change = Change {
            name: "Demo".to_owned(),
            package: "A.B".to_owned(),
            path: None,
            from: Some("1.0".to_owned()),
            to: Some("2.0".to_owned()),
            time: 0,
        };
        let version = Some("2.0.0.17".to_owned());
        let finding = judge(&change, version.clone(), false);
        assert_eq!(finding, Finding::Expected(version));
        assert!(matches!(judge(&change, None, false), Finding::Unknown(_)));
    }
}
