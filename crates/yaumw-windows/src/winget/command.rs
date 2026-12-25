//! The program `winget.exe`, for what its programming interface cannot do.
//!
//! The interface always works with the rights of the user. The program can be
//! started as administrator.

use windows_core::HRESULT;

use super::{Installed, Refusal, WingetError};
use crate::packaged;
use crate::shell::{self, Rights};

const APP_INSTALLER: &str = "Microsoft.DesktopAppInstaller_8wekyb3d8bbwe";
/// The catalog of Microsoft. Its IDs may mean something else elsewhere.
const CATALOG: &str = "winget";
/// From `winget error`.
const RESTART_REQUIRED_TO_FINISH: u32 = 0x8A15_0109;

/// Updates a program without reporting progress.
pub fn upgrade(id: &str, rights: Rights) -> Result<Installed, WingetError> {
    let arguments = arguments(id).ok_or_else(|| WingetError::UnknownPackage(id.to_owned()))?;
    // The full path cannot be replaced by another program, and it works even
    // if the short name does not.
    let app = packaged::installed(APP_INSTALLER)?.ok_or(WingetError::NotInstalled)?;
    let program = app.folder.join("winget.exe");
    let code = shell::run_console(program, &arguments, rights).map_err(|error| {
        // The user may decline when Windows asks for permission.
        WingetError::Refused {
            reason: Refusal::Other(0),
            code: error.code(),
        }
    })?;
    judge(code)
}

/// Does not agree to any license, since that is up to the user.
fn arguments(id: &str) -> Option<String> {
    let is_harmless =
        |c: char| c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | '+') || !c.is_ascii();
    let is_id = !id.is_empty() && !id.starts_with('-') && id.chars().all(is_harmless);
    is_id.then(|| {
        format!(
            "upgrade --id {id} --exact --source {CATALOG} --include-unknown --disable-interactivity"
        )
    })
}

fn judge(code: u32) -> Result<Installed, WingetError> {
    match code {
        0 => Ok(Installed {
            needs_restart: false,
        }),
        RESTART_REQUIRED_TO_FINISH => Ok(Installed {
            needs_restart: true,
        }),
        _ => Err(WingetError::Refused {
            reason: Refusal::Other(0),
            code: HRESULT(code.cast_signed()),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_ids_reach_the_command_line() {
        assert!(arguments("Microsoft.VCRedist.2015+.x64").is_some());
        for id in ["", "--all", "a b", "a\" --all", "a&b", r"ARP\Machine\X"] {
            assert_eq!(arguments(id), None, "{id}");
        }
    }

    #[test]
    fn a_pending_restart_is_a_success() {
        assert!(!judge(0).unwrap().needs_restart);
        assert!(judge(RESTART_REQUIRED_TO_FINISH).unwrap().needs_restart);
        assert!(judge(1).is_err());
    }
}
