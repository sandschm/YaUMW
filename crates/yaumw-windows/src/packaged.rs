//! Apps in the package format of Windows.

use std::path::PathBuf;

use windows::ApplicationModel::PackageSignatureKind;
use windows::Management::Deployment::PackageManager;
use windows::core::{HSTRING, Result};

/// The family names of all apps of the user that come from the store.
/// Everything else is updated by whoever installed it.
pub fn from_store() -> Result<Vec<String>> {
    let packages = PackageManager::new()?.FindPackagesByUserSecurityId(&HSTRING::new())?;
    let mut families = Vec::new();
    for package in packages {
        if package.SignatureKind()? == PackageSignatureKind::Store {
            families.push(package.Id()?.FamilyName()?.to_string_lossy());
        }
    }
    Ok(families)
}

/// A part of Windows that is updated like an app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagedApp {
    pub version: String,
    pub folder: PathBuf,
}

/// Looks an app of the user up by its family name.
pub fn installed(family: &str) -> Result<Option<PackagedApp>> {
    let packages = PackageManager::new()?
        .FindPackagesByUserSecurityIdPackageFamilyName(&HSTRING::new(), &HSTRING::from(family))?;
    let Some(package) = packages.into_iter().next() else {
        return Ok(None);
    };
    let version = package.Id()?.Version()?;
    Ok(Some(PackagedApp {
        version: format!(
            "{}.{}.{}.{}",
            version.Major, version.Minor, version.Build, version.Revision
        ),
        folder: PathBuf::from(package.InstalledPath()?.to_os_string()),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn family_names_end_with_the_publisher() {
        // Servers have no store, so the list may be empty.
        for family in from_store().unwrap() {
            assert!(family.contains('_'), "{family}");
        }
    }

    #[test]
    fn unknown_apps_are_no_error() {
        assert_eq!(installed("Nobody.Nothing_8wekyb3d8bbwe").unwrap(), None);
    }
}
