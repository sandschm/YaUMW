//! Opens files, folders and addresses like a double click.

use std::ffi::OsStr;

use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_FAILED, WAIT_TIMEOUT};
use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
use windows::Win32::UI::Shell::{
    SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
    ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL};
use windows::core::{Error, PCWSTR, Result, w};

use crate::text::wide;

const POLL_INTERVAL: u32 = 1000;

/// Installers may ask for administrator rights this way.
pub fn open(target: impl AsRef<OsStr>) -> Result<()> {
    match start(target.as_ref(), "", Rights::Same, true)? {
        // SAFETY: The handle is closed exactly once.
        Some(process) => unsafe { CloseHandle(process) },
        None => Ok(()),
    }
}

/// Starts a program like `open` and waits until it has ended.
pub fn run(program: impl AsRef<OsStr>) -> Result<()> {
    finish(start(program.as_ref(), "", Rights::Same, true)?).map(|_| ())
}

/// Whose rights a program gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rights {
    Same,
    /// Windows asks the user first.
    Administrator,
}

/// Runs a console program and returns its exit code. Its window is only visible
/// if it has more rights, so that the user sees what they have allowed.
pub fn run_console(program: impl AsRef<OsStr>, arguments: &str, rights: Rights) -> Result<u32> {
    let is_visible = rights == Rights::Administrator;
    finish(start(program.as_ref(), arguments, rights, is_visible)?)
}

/// Runs an installer until it has ended or `is_done` says so. Returns its exit
/// code only if it has ended.
pub fn run_until(
    program: impl AsRef<OsStr>,
    arguments: &str,
    is_done: &mut dyn FnMut() -> bool,
) -> Result<Option<u32>> {
    let Some(process) = start(program.as_ref(), arguments, Rights::Same, true)? else {
        return Ok(Some(0));
    };
    let result = loop {
        match wait(process, POLL_INTERVAL) {
            Ok(None) if is_done() => break Ok(None),
            Ok(None) => {}
            result => break result,
        }
    };
    // SAFETY: The handle is closed exactly once.
    unsafe { CloseHandle(process) }?;
    result
}

fn finish(process: Option<HANDLE>) -> Result<u32> {
    // There is no process if a program that is already running takes over.
    let Some(process) = process else {
        return Ok(0);
    };
    let result = wait(process, INFINITE);
    // SAFETY: The handle is closed exactly once.
    unsafe { CloseHandle(process) }?;
    Ok(result?.unwrap_or_default())
}

/// Returns the exit code if the process ends in time.
fn wait(process: HANDLE, milliseconds: u32) -> Result<Option<u32>> {
    // SAFETY: Callers pass a handle that is still open.
    let result = unsafe { WaitForSingleObject(process, milliseconds) };
    if result == WAIT_FAILED {
        return Err(Error::from_thread());
    }
    if result == WAIT_TIMEOUT {
        return Ok(None);
    }
    let mut code = 0;
    // SAFETY: As above, and `code` outlives the call.
    unsafe { GetExitCodeProcess(process, &mut code) }?;
    Ok(Some(code))
}

/// Errors are up to the caller, so Windows must not show a message of its own.
fn start(
    target: &OsStr,
    arguments: &str,
    rights: Rights,
    is_visible: bool,
) -> Result<Option<HANDLE>> {
    let target = wide(target);
    let arguments = wide(arguments);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: u32::try_from(size_of::<SHELLEXECUTEINFOW>()).unwrap_or_default(),
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: match rights {
            Rights::Same => PCWSTR::null(),
            Rights::Administrator => w!("runas"),
        },
        lpFile: PCWSTR(target.as_ptr()),
        lpParameters: PCWSTR(arguments.as_ptr()),
        nShow: if is_visible {
            SW_SHOWNORMAL.0
        } else {
            SW_HIDE.0
        },
        ..Default::default()
    };
    // SAFETY: The texts are terminated and outlive the call.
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

    #[test]
    fn exit_codes_are_passed_on() {
        let code = run_console("cmd.exe", "/c exit 7", Rights::Same).unwrap();
        assert_eq!(code, 7);
        let code = run_until("cmd.exe", "/c exit 7", &mut || false).unwrap();
        assert_eq!(code, Some(7));
        // The program goes on, but nobody waits for it any more.
        let slow = "/c ping -n 5 127.0.0.1 >nul";
        assert_eq!(run_until("cmd.exe", slow, &mut || true).unwrap(), None);
    }
}
