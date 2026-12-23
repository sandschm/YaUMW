//! Lets winget install an update or an older version.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use super::{InstallError, InstallOutcome, Installer, Step};
use crate::check::{CheckEntry, UpdateStatus};
use crate::download::Progress;
use crate::fetch::FetchedFile;
use crate::history::{Change, History};
use crate::tr;
use crate::winget::{Installed, PackageManager, WingetProgress};

#[derive(Clone)]
pub struct WingetInstaller {
    manager: Arc<dyn PackageManager>,
    history: History,
}

impl WingetInstaller {
    pub fn new(manager: Arc<dyn PackageManager>, history: History) -> Self {
        Self { manager, history }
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
            &Change {
                from: change.to.clone(),
                to: Some(version.to_owned()),
                time: now(),
                ..change.clone()
            },
        ))
    }

    /// The update is in place at this point, so nothing here is an error.
    fn finish(&self, installed: Installed, change: &Change) -> InstallOutcome {
        let mut hints = Vec::new();
        if installed.needs_restart {
            hints.push(tr!(
                "Windows has to be restarted to finish",
                "Zum Abschluss muss Windows neu gestartet werden"
            ));
        }
        if let Err(error) = self.history.record(change) {
            hints.push(tr!(
                "Not added to the history: {error}",
                "Nicht im Verlauf vermerkt: {error}"
            ));
        }
        if hints.is_empty() {
            InstallOutcome::Installed
        } else {
            InstallOutcome::InstalledWithHint {
                hint: hints.join(". "),
            }
        }
    }
}

impl Installer for WingetInstaller {
    fn needs_files(&self) -> bool {
        false
    }

    fn needs_closed_program(&self) -> bool {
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
            &Change {
                name: entry.name.clone(),
                package: id.to_owned(),
                path: entry.path.clone(),
                from: entry.installed.clone(),
                to,
                time: now(),
            },
        ))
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
        let installer = WingetInstaller::new(manager.clone(), history);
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
        assert_eq!(outcome, InstallOutcome::Installed);
        assert!(matches!(steps[..], [Step::Downloading(_)]));

        let changes = installer.history.changes().unwrap();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].previous(), Some("1.0"));
        installer.restore(&changes[0], &mut |_| {}).unwrap();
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
            Ok(InstallOutcome::InstalledWithHint { .. })
        ));
    }
}
