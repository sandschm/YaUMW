//! Reads the registry. Missing keys are normal and mean "not installed".

use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

use crate::github;

/// 32-bit launchers end up below this key on every 64-bit system.
const SOFTWARE_32_BIT: &str = r"SOFTWARE\WOW6432Node";

pub fn user_text(path: &str, name: &str) -> Option<String> {
    CURRENT_USER.open(path).ok()?.get_string(name).ok()
}

/// Lists the keys below a key of a 32-bit program.
pub fn entries(path: &str) -> Vec<(String, Key)> {
    let Ok(parent) = LOCAL_MACHINE.open(format!(r"{SOFTWARE_32_BIT}\{path}")) else {
        return Vec::new();
    };
    let Ok(names) = parent.keys() else {
        return Vec::new();
    };
    names
        .filter_map(|name| Some((name.clone(), parent.open(&name).ok()?)))
        .collect()
}

/// Asks Windows for the version of an installed program. `program` is a name as
/// in `github::key`.
pub fn installed_version(program: &str) -> Option<String> {
    const PROGRAMS: &str = r"Microsoft\Windows\CurrentVersion\Uninstall";
    let folders = [
        LOCAL_MACHINE.open(format!(r"SOFTWARE\{PROGRAMS}")),
        LOCAL_MACHINE.open(format!(r"{SOFTWARE_32_BIT}\{PROGRAMS}")),
        CURRENT_USER.open(format!(r"SOFTWARE\{PROGRAMS}")),
    ];
    for folder in folders.into_iter().flatten() {
        let Ok(names) = folder.keys() else { continue };
        for entry in names.filter_map(|name| folder.open(name).ok()) {
            let is_wanted = entry
                .get_string("DisplayName")
                .is_ok_and(|name| github::key(&name) == program);
            if is_wanted && let Ok(version) = entry.get_string("DisplayVersion") {
                return Some(version);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_programs_have_no_version() {
        assert_eq!(installed_version("no such program"), None);
    }
}
