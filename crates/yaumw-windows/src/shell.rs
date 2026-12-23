//! Opens files, folders and addresses like a double click.

use std::ffi::OsStr;

use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{Error, PCWSTR, Result, w};

use crate::text::wide;

/// Anything above this value means success, for historical reasons.
const LARGEST_ERROR: isize = 32;

/// Installers may ask for administrator rights this way.
pub fn open(target: impl AsRef<OsStr>) -> Result<()> {
    let target = wide(target);
    // SAFETY: `target` is terminated and outlives the call.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(target.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize > LARGEST_ERROR {
        Ok(())
    } else {
        Err(Error::from_thread())
    }
}
