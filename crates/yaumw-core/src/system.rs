//! What this PC looks like, for the log.

use windows_registry::LOCAL_MACHINE;
use yaumw_windows::packaged;

const WINDOWS: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
const ENVIRONMENT: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";
const APP_INSTALLER: &str = "Microsoft.DesktopAppInstaller_8wekyb3d8bbwe";
const STORE: &str = "Microsoft.WindowsStore_8wekyb3d8bbwe";

/// Names the versions that matter for updates, and nothing personal.
pub fn describe() -> String {
    let text = |path: &str, name: &str| {
        let key = LOCAL_MACHINE.open(path).ok()?;
        key.get_string(name).ok()
    };
    let build = text(WINDOWS, "CurrentBuild").unwrap_or_else(|| "?".to_owned());
    let revision = LOCAL_MACHINE
        .open(WINDOWS)
        .and_then(|key| key.get_u32("UBR"))
        .unwrap_or_default();
    let processor = text(ENVIRONMENT, "PROCESSOR_ARCHITECTURE").unwrap_or_default();
    format!(
        "Windows {build}.{revision} {processor}, App Installer {}, Microsoft Store {}",
        app(APP_INSTALLER),
        app(STORE)
    )
}

fn app(family: &str) -> String {
    match packaged::installed(family) {
        Ok(Some(app)) => app.version,
        Ok(None) => "-".to_owned(),
        Err(error) => error.message(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_build_of_windows_is_known() {
        let text = describe();
        assert!(
            text.starts_with("Windows ") && !text.contains('?'),
            "{text}"
        );
    }
}
