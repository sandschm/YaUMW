//! Opens files, folders and addresses like a double click.

use std::ffi::OsStr;

use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_FAILED};
use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
use windows::Win32::UI::Shell::{
    SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
    ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL};
use windows::core::{Error, PCWSTR, Result, w};

use crate::text::wide;

/// Installers may ask for administrator rights this way.
pub fn open(target: impl AsRef<OsStr>) -> Result<()> {
    match start(target.as_ref(), "", Rights::Same)? {
        // SAFETY: The handle is closed exactly once.
        Some(process) => unsafe { CloseHandle(process) },
        None => Ok(()),
    }
}

/// Starts a program like `open` and waits until it has ended.
pub fn run(program: impl AsRef<OsStr>) -> Result<()> {
    finish(start(program.as_ref(), "", Rights::Same)?).map(|_| ())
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
    finish(start(program.as_ref(), arguments, rights)?)
}

fn finish(process: Option<HANDLE>) -> Result<u32> {
    // There is no process if a program that is already running takes over.
    let Some(process) = process else {
        return Ok(0);
    };
    let mut code = 0;
    // SAFETY: The handle is valid and closed exactly once.
    unsafe {
        let result = WaitForSingleObject(process, INFINITE);
        let error = Error::from_thread();
        let answer = GetExitCodeProcess(process, &mut code);
        CloseHandle(process)?;
        if result == WAIT_FAILED {
            return Err(error);
        }
        answer?;
    }
    Ok(code)
}

/// Errors are up to the caller, so Windows must not show a message of its own.
fn start(target: &OsStr, arguments: &str, rights: Rights) -> Result<Option<HANDLE>> {
    let target = wide(target);
    let arguments = wide(arguments);
    let is_visible = arguments.len() == 1 || rights == Rights::Administrator;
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
    }
}
