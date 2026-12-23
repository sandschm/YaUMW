//! Finds and closes running programs.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WPARAM};
use windows::Win32::System::ProcessStatus::EnumProcesses;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE,
};
use windows::core::{BOOL, PWSTR, Result};

const MAX_PATH_LENGTH: usize = 32 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Process {
    pub id: u32,
    pub path: PathBuf,
}

/// Lists all programs that the user may see. Those of the system itself are
/// left out.
pub fn running() -> Result<Vec<Process>> {
    let mut ids = vec![0; 1024];
    loop {
        let size = u32::try_from(size_of_val(ids.as_slice())).unwrap_or(u32::MAX);
        let mut used = 0;
        // SAFETY: The buffer has the given size.
        unsafe { EnumProcesses(ids.as_mut_ptr(), size, &mut used)? };
        if used < size {
            ids.truncate(used as usize / size_of::<u32>());
            break;
        }
        ids.resize(ids.len() * 2, 0);
    }
    Ok(ids
        .into_iter()
        .filter_map(|id| {
            Some(Process {
                id,
                path: path(id)?,
            })
        })
        .collect())
}

fn path(id: u32) -> Option<PathBuf> {
    let mut buffer = vec![0; MAX_PATH_LENGTH];
    let mut length = u32::try_from(buffer.len()).ok()?;
    // SAFETY: The handle is closed exactly once, and `length` is the size of
    // the buffer.
    let result = unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let result = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        );
        // Nothing can be done about a handle that does not close.
        let _ = CloseHandle(process);
        result
    };
    result.ok()?;
    Some(OsString::from_wide(&buffer[..length as usize]).into())
}

/// Whether one of the programs shows a window.
pub fn has_window(processes: &[Process]) -> bool {
    !windows(processes).is_empty()
}

/// Asks the programs to close, like a click on the cross. They may refuse,
/// e.g. because of unsaved documents.
pub fn close(processes: &[Process]) {
    for window in windows(processes) {
        // SAFETY: A window that no longer exists only leads to an error, which
        // means that there is nothing left to close.
        let _ = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }
}

fn windows(processes: &[Process]) -> Vec<HWND> {
    let mut all: Vec<HWND> = Vec::new();
    // SAFETY: `collect` only uses the pointer during this call. An error means
    // that there are no windows.
    let _ = unsafe { EnumWindows(Some(collect), LPARAM(&raw mut all as isize)) };
    all.retain(|window| {
        let mut id = 0;
        // SAFETY: Both functions accept windows that no longer exist.
        let is_visible = unsafe {
            GetWindowThreadProcessId(*window, Some(&mut id));
            IsWindowVisible(*window).as_bool()
        };
        is_visible && processes.iter().any(|process| process.id == id)
    });
    all
}

unsafe extern "system" fn collect(window: HWND, windows: LPARAM) -> BOOL {
    // SAFETY: `windows` passes a pointer to a vector that nobody else uses.
    let windows = unsafe { &mut *(windows.0 as *mut Vec<HWND>) };
    windows.push(window);
    true.into()
}

/// The programs that were started from a folder.
pub fn inside<'a>(processes: &'a [Process], folder: &'a Path) -> impl Iterator<Item = &'a Process> {
    let folder = comparable(folder);
    processes
        .iter()
        .filter(move |process| comparable(&process.path).starts_with(&folder))
}

/// Windows does not tell apart upper and lower case, but Rust does.
fn comparable(path: &Path) -> PathBuf {
    PathBuf::from(path.to_string_lossy().to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_test_is_running_without_a_window() {
        let own: Vec<Process> = running()
            .unwrap()
            .into_iter()
            .filter(|process| process.id == std::process::id())
            .collect();
        assert_eq!(own.len(), 1);
        assert!(own[0].path.is_absolute());
        assert!(!has_window(&own));
        close(&own);
    }

    #[test]
    fn only_programs_inside_the_folder_count() {
        let process = |path: &str| Process {
            id: 1,
            path: path.into(),
        };
        let processes = [
            process(r"C:\Program Files\VideoLAN\VLC\vlc.exe"),
            process(r"C:\Program Files\VideoLAN\VLC2\vlc.exe"),
        ];
        let folder = Path::new(r"c:\program files\videolan\vlc\");
        let found: Vec<_> = inside(&processes, folder).collect();
        assert_eq!(found, [&processes[0]]);
    }
}
