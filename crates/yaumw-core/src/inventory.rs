//! Finds installed programs.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::winget::{Package, PackageError, PackageManager};

/// winget writes this if a program does not state its version.
const NO_VERSION: &str = "Unknown";
/// IDs that winget makes up for games which their launcher takes care of.
const GAME_IDS: [&str; 2] = [r"\Steam App ", r"\Uplay Install "];

/// Leaves out what is no program of its own or belongs to a game launcher.
pub fn scan(manager: &dyn PackageManager) -> Result<Vec<Package>, PackageError> {
    let packages: Vec<_> = manager.installed()?.into_iter().filter_map(tidy).collect();
    let classic: HashSet<String> = packages
        .iter()
        .filter(|package| package.family_name.is_none())
        .map(short_name)
        .collect();
    Ok(packages
        .into_iter()
        .filter(|package| !is_companion(package, &classic))
        .collect())
}

/// GOG uses nothing but the number of the game, e.g. `1207658924_is1`.
fn is_gog_game(id: &str) -> bool {
    let name = id.rsplit('\\').next().unwrap_or_default();
    id.starts_with("ARP")
        && name
            .strip_suffix("_is1")
            .is_some_and(|number| !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()))
}

fn tidy(mut package: Package) -> Option<Package> {
    let is_game = GAME_IDS.iter().any(|part| package.id.contains(part)) || is_gog_game(&package.id);
    let family = package.family_name.as_deref().unwrap_or_default();
    if is_game || is_web_app(family) {
        return None;
    }
    // Some installers register their folder in quotes.
    package.location = package
        .location
        .map(|path| PathBuf::from(path.to_string_lossy().trim_matches('"')));
    package.installed = package.installed.filter(|version| version != NO_VERSION);
    Some(package)
}

/// Some classic programs bring a packaged app that only adds menu entries.
fn is_companion(package: &Package, classic: &HashSet<String>) -> bool {
    package.family_name.is_some()
        && package.latest.is_none()
        && classic.contains(&short_name(package))
}

fn short_name(package: &Package) -> String {
    let name = package.name.to_lowercase();
    name.strip_prefix("microsoft ").unwrap_or(&name).to_owned()
}

/// Browsers store web shortcuts as apps such as `www.example.com-8C12F3A0_abc`.
fn is_web_app(family: &str) -> bool {
    let name = family.split('_').next().unwrap_or_default();
    name.rsplit_once('-').is_some_and(|(address, hash)| {
        address.contains('.') && hash.len() == 8 && hash.chars().all(|c| c.is_ascii_hexdigit())
    })
}

/// Windows does not tell apart upper and lower case, but Rust does.
pub fn is_inside(path: &Path, folder: &Path) -> bool {
    let comparable =
        |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase().replace('/', "\\"));
    comparable(path).starts_with(comparable(folder))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(id: &str, family_name: Option<&str>) -> Package {
        Package {
            id: id.to_owned(),
            installed: Some(NO_VERSION.to_owned()),
            family_name: family_name.map(str::to_owned),
            ..Package::default()
        }
    }

    #[test]
    fn games_and_web_shortcuts_are_hidden() {
        for (id, family, is_visible) in [
            (r"ARP\Machine\X64\Steam App 431960", None, false),
            (r"ARP\Machine\X86\Uplay Install 22", None, false),
            (r"ARP\Machine\X86\1207658924_is1", None, false),
            (r"ARP\Machine\X86\{B0FDA062}_is1", None, true),
            (r"ARP\Machine\X86\Vivaldi", None, true),
            (
                r"MSIX\www.example.com-812C6577_1.0_neutral__9z9g",
                Some("www.example.com-812c6577_9z9g"),
                false,
            ),
            (
                r"MSIX\Microsoft.Paint_11.2609.441.0_x64__8wek",
                Some("microsoft.paint_8wek"),
                true,
            ),
        ] {
            assert_eq!(tidy(package(id, family)).is_some(), is_visible, "{id}");
        }
    }

    #[test]
    fn companions_of_classic_programs_are_hidden() {
        let named = |name: &str, family: Option<&str>| Package {
            name: name.to_owned(),
            ..package("x", family)
        };
        let classic = HashSet::from([short_name(&named("Microsoft OneDrive", None))]);
        assert!(is_companion(&named("OneDrive", Some("a_b")), &classic));
        assert!(!is_companion(&named("Paint", Some("a_b")), &classic));
        assert!(!is_companion(&named("OneDrive", None), &classic));
    }

    #[test]
    fn missing_versions_are_not_shown_as_a_version() {
        let tidied = tidy(package("CreativeTechnology.OpenAL", None)).unwrap();
        assert_eq!(tidied.installed, None);
    }

    #[test]
    fn folders_are_compared_like_windows_does() {
        let folder = Path::new(r"C:\Users\x\AppData\Local\JetBrains\IDEA");
        assert!(is_inside(
            Path::new("c:/users/x/appdata/local/jetbrains/idea/"),
            folder
        ));
        assert!(!is_inside(
            Path::new(r"C:\Users\x\AppData\Local\JetBrains\IDEA2"),
            folder
        ));
    }
}
