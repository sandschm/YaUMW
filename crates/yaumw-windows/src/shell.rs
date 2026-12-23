//! Opens files, folders and addresses like a double click.

use std::ffi::OsStr;

use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_FAILED};
use windows::Win32::System::Threading::{INFINITE, WaitForSingleObject};
use windows::Win32::UI::Shell::{
    SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
    ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{Error, PCWSTR, Result};

use crate::text::wide;

/// Installers may ask for administrator rights this way.
pub fn open(target: impl AsRef<OsStr>) -> Result<()> {
    match start(target.as_ref())? {
        // SAFETY: The handle is closed exactly once.
        Some(process) => unsafe { CloseHandle(process) },
        None => Ok(()),
    }
}

/// Starts a program like `open` and waits until it has ended.
pub fn run(program: impl AsRef<OsStr>) -> Result<()> {
    // There is no process if a program that is already running takes over.
    let Some(process) = start(program.as_ref())? else {
        return Ok(());
    };
    // SAFETY: The handle is valid and closed exactly once.
    unsafe {
        let result = WaitForSingleObject(process, INFINITE);
        let error = Error::from_thread();
        CloseHandle(process)?;
        if result == WAIT_FAILED {
            return Err(error);
        }
    }
    Ok(())
}

/// Errors are up to the caller, so Windows must not show a message of its own.
fn start(target: &OsStr) -> Result<Option<HANDLE>> {
    let target = wide(target);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: u32::try_from(size_of::<SHELLEXECUTEINFOW>()).unwrap_or_default(),
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpFile: PCWSTR(target.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: `target` is terminated and outlives the call.
    unsafe { ShellExecuteExW(&mut info) }?;
    Ok(Some(info.hProcess).filter(|process| !process.is_invalid()))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn programs_are_awaited() {
        let folder = tempfile::tempdir().unwrap();
        let script = folder.path().join("slow installer.cmd");
        let result = folder.path().join("done.txt");
        let text = format!(
            "@ping -n 2 127.0.0.1 >nul\r\n@echo x> \"{}\"\r\n@exit\r\n",
            result.display()
        );
        fs::write(&script, text).unwrap();
        run(&script).unwrap();
        assert!(result.exists());
        assert!(run(folder.path().join("missing.exe")).is_err());
    }
}
