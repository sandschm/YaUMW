//! Finds and closes running programs.

use std::env;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use yaumw_windows::process::{self, Process};

use crate::inventory::is_inside;

const CLOSE_TIMEOUT: Duration = Duration::from_secs(20);
const POLL_INTERVAL: Duration = Duration::from_millis(300);

/// Folders that belong to many programs at once.
const SHARED_FOLDERS: [&str; 7] = [
    "ProgramFiles",
    "ProgramFiles(x86)",
    "ProgramData",
    "LOCALAPPDATA",
    "APPDATA",
    "USERPROFILE",
    "SystemRoot",
];

pub trait RunningPrograms: Send + Sync {
    /// Whether a program from this folder shows a window. Others usually do
    /// not mind being updated.
    fn is_running(&self, folder: &Path) -> io::Result<bool>;
    /// Asks the program to close, like a click on the cross. Returns whether
    /// it did. It may refuse, e.g. because of unsaved documents.
    fn close(&self, folder: &Path) -> io::Result<bool>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemRunningPrograms;

impl RunningPrograms for SystemRunningPrograms {
    fn is_running(&self, folder: &Path) -> io::Result<bool> {
        Ok(process::has_window(&processes(folder)?))
    }

    fn close(&self, folder: &Path) -> io::Result<bool> {
        process::close(&processes(folder)?);
        let start = Instant::now();
        while self.is_running(folder)? {
            if start.elapsed() > CLOSE_TIMEOUT {
                return Ok(false);
            }
            thread::sleep(POLL_INTERVAL);
        }
        Ok(true)
    }
}

fn processes(folder: &Path) -> io::Result<Vec<Process>> {
    let running = process::running().map_err(|error| io::Error::other(error.message()))?;
    Ok(process::inside(&running, folder).cloned().collect())
}

/// The folder that belongs to this program alone, if there is one. Otherwise
/// YaUMW would close programs that have nothing to do with the update.
pub fn program_folder(location: &Path) -> Option<&Path> {
    let mut shared: Vec<PathBuf> = SHARED_FOLDERS
        .iter()
        .filter_map(env::var_os)
        .map(PathBuf::from)
        .collect();
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        shared.push(Path::new(&local).join("Programs"));
    }
    shared.extend(env::current_exe());
    is_specific(location, &shared).then_some(location)
}

fn is_specific(folder: &Path, shared: &[PathBuf]) -> bool {
    let is_drive = folder.parent().is_none();
    !is_drive && !shared.iter().any(|other| is_inside(other, folder))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_folders_are_never_closed() {
        let shared = [
            PathBuf::from(r"C:\Program Files"),
            PathBuf::from(r"C:\Users\x\AppData\Local"),
        ];
        for (folder, expected) in [
            (r"C:\Program Files\VideoLAN\VLC\", true),
            (r"C:\Users\x\AppData\Local\Discord", true),
            (r"D:\Tools", true),
            (r"c:\program files\", false),
            (r"C:\Users\x", false),
            (r"C:\", false),
        ] {
            let is_specific = is_specific(Path::new(folder), &shared);
            assert_eq!(is_specific, expected, "{folder}");
        }
    }

    #[test]
    fn own_folder_is_left_alone() {
        let own = env::current_exe().unwrap();
        assert_eq!(program_folder(own.parent().unwrap()), None);
    }

    #[test]
    fn this_test_shows_no_window() {
        let own = env::current_exe().unwrap();
        let folder = own.parent().unwrap();
        assert!(!SystemRunningPrograms.is_running(folder).unwrap());
        assert!(SystemRunningPrograms.close(folder).unwrap());
    }
}
