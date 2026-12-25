//! The way of a single update, shared by command line and window.

use std::path::Path;

use anyhow::{Context, bail};
use yaumw_core::check::CheckEntry;
use yaumw_core::fetch::{FetchedFile, Proof, UpdateFetcher};
use yaumw_core::history::Change;
use yaumw_core::install::{
    InstallOutcome, RunningPrograms, Step, UpdateInstaller, WingetInstaller, program_folder,
};
use yaumw_core::tr;

/// Follows an update and answers questions on behalf of the user.
pub trait Observer {
    fn step(&mut self, step: Step);
    fn fetched(&mut self, files: &[FetchedFile]);
    /// Whether a running program may be closed now.
    fn may_close(&mut self, program: &str) -> anyhow::Result<bool>;
}

pub struct Processor<R> {
    fetcher: UpdateFetcher,
    installer: UpdateInstaller,
    programs: R,
}

impl<R: RunningPrograms> Processor<R> {
    pub fn new(fetcher: UpdateFetcher, installer: UpdateInstaller, programs: R) -> Self {
        Self {
            fetcher,
            installer,
            programs,
        }
    }

    /// Loads and verifies an update without installing it.
    pub fn download(
        &self,
        entry: &CheckEntry,
        observer: &mut dyn Observer,
    ) -> anyhow::Result<Vec<FetchedFile>> {
        let files = self.fetcher.fetch(entry, &mut |progress| {
            observer.step(Step::Downloading(progress));
        })?;
        observer.fetched(&files);
        if files
            .iter()
            .any(|file| file.proof == Proof::ForeignSignature)
        {
            bail!(tr!(
                "The download was rejected",
                "Der Download wurde abgelehnt"
            ));
        }
        Ok(files)
    }

    pub fn install(
        &self,
        entry: &CheckEntry,
        observer: &mut dyn Observer,
    ) -> anyhow::Result<InstallOutcome> {
        let installer = self.installer.for_source(entry.source).with_context(|| {
            tr!(
                "This source has no installation",
                "Für diese Quelle gibt es keine Installation"
            )
        })?;
        let files = if installer.needs_files() {
            self.download(entry, observer)?
        } else {
            Vec::new()
        };
        if installer.needs_closed_program(entry)
            && let Some(folder) = entry.path.as_deref().and_then(program_folder)
        {
            close_program(&self.programs, &entry.name, folder, observer)?;
        }
        Ok(installer.install(entry, &files, &mut |step| observer.step(step))?)
    }
}

/// Makes sure that a program is closed, unless the user does not want that.
fn close_program(
    programs: &impl RunningPrograms,
    name: &str,
    folder: &Path,
    observer: &mut dyn Observer,
) -> anyhow::Result<()> {
    if !programs.is_running(folder)? {
        return Ok(());
    }
    if !observer.may_close(name)? {
        bail!(tr!("{name} is still running", "{name} läuft noch"));
    }
    if !programs.close(folder)? {
        bail!(tr!(
            "{name} did not close, maybe it asks about saving",
            "{name} hat sich nicht beendet, vielleicht fragt es nach dem Speichern"
        ));
    }
    Ok(())
}

/// Goes back to the version from before an update.
pub fn restore(
    installer: &WingetInstaller,
    programs: &impl RunningPrograms,
    change: &Change,
    observer: &mut dyn Observer,
) -> anyhow::Result<InstallOutcome> {
    if let Some(folder) = change.path.as_deref().and_then(program_folder) {
        close_program(programs, &change.name, folder, observer)?;
    }
    Ok(installer.restore(change, &mut |step| observer.step(step))?)
}

pub fn describe(proof: Proof) -> String {
    match proof {
        Proof::CatalogChecksum => tr!(
            "Verified: checksum of winget matches",
            "Geprüft: Prüfsumme von winget stimmt"
        ),
        Proof::Signature => tr!(
            "Verified: signed by the publisher",
            "Geprüft: vom Hersteller signiert"
        ),
        Proof::Checksum => tr!(
            "Verified: checksum of the publisher matches",
            "Geprüft: Prüfsumme des Herstellers stimmt"
        ),
        Proof::None => tr!(
            "NOT VERIFIED: neither signature nor checksum available",
            "UNGEPRÜFT: weder Signatur noch Prüfsumme vorhanden"
        ),
        Proof::ForeignSignature => tr!(
            "REJECTED: signed by somebody else, please do not install",
            "ABGELEHNT: von jemand anderem signiert, bitte nicht installieren"
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::io;
    use std::rc::Rc;
    use std::sync::Mutex;

    use yaumw_core::check::{SourceKind, UpdateStatus};
    use yaumw_core::install::{InstallError, Installer};

    use super::*;

    /// A program that is running and may refuse to close.
    struct FakePrograms {
        obeys: bool,
        is_running: Mutex<bool>,
    }

    impl RunningPrograms for FakePrograms {
        fn is_running(&self, _: &Path) -> io::Result<bool> {
            Ok(*self.is_running.lock().unwrap())
        }
        fn close(&self, _: &Path) -> io::Result<bool> {
            *self.is_running.lock().unwrap() = !self.obeys;
            Ok(self.obeys)
        }
    }

    struct CountingInstaller(Rc<Cell<u32>>);

    impl Installer for CountingInstaller {
        fn needs_files(&self) -> bool {
            false
        }
        fn needs_closed_program(&self, _: &CheckEntry) -> bool {
            true
        }
        fn install(
            &self,
            _: &CheckEntry,
            _: &[FetchedFile],
            _: &mut dyn FnMut(Step),
        ) -> Result<InstallOutcome, InstallError> {
            self.0.set(self.0.get() + 1);
            Ok(InstallOutcome::Installed {
                version: None,
                hint: None,
            })
        }
    }

    struct Answer(bool);

    impl Observer for Answer {
        fn step(&mut self, _: Step) {}
        fn fetched(&mut self, _: &[FetchedFile]) {}
        fn may_close(&mut self, _: &str) -> anyhow::Result<bool> {
            Ok(self.0)
        }
    }

    #[test]
    fn running_programs_are_only_updated_after_they_have_closed() {
        let entry = CheckEntry {
            name: "Demo".to_owned(),
            source: SourceKind::Winget,
            package: Some("A.B".to_owned()),
            path: Some(r"D:\Tools\Demo".into()),
            installed: None,
            status: UpdateStatus::UpToDate,
        };
        for (answer, obeys, expected) in [(true, true, 1), (true, false, 0), (false, true, 0)] {
            let count = Rc::new(Cell::new(0));
            let programs = FakePrograms {
                obeys,
                is_running: Mutex::new(true),
            };
            let installer = UpdateInstaller::default()
                .with(SourceKind::Winget, CountingInstaller(count.clone()));
            let processor = Processor::new(UpdateFetcher::default(), installer, programs);
            let result = processor.install(&entry, &mut Answer(answer));
            assert_eq!(result.is_ok(), expected == 1);
            assert_eq!(count.get(), expected);
        }
    }
}
