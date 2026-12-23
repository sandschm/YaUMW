//! Apps in the package format of Windows.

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
}
