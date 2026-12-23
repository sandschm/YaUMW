//! Steam games.
//!
//! Everything comes from the files of Steam itself, so it is as recent as the
//! last time Steam was running.

mod app_info;
mod text;

use std::fs;
use std::path::{Path, PathBuf};

use super::registry;
use crate::check::{CheckEntry, CheckError, LauncherSource, Reason, SourceKind, UpdateStatus};
use app_info::AppInfo;
use text::Node;

const LIBRARIES: &str = r"steamapps\libraryfolders.vdf";
const APP_INFO: &str = r"appcache\appinfo.vdf";
/// Shared parts that Steam keeps up to date on its own.
const REDISTRIBUTABLES: &str = "228980";
const DEFAULT_BRANCH: &str = "public";
/// Set in `StateFlags` as soon as Steam knows about an update.
const UPDATE_REQUIRED: u64 = 2;

#[derive(Debug, Clone)]
pub struct SteamSource {
    /// Where Steam itself is installed.
    folder: Option<PathBuf>,
}

impl SteamSource {
    pub fn new(folder: Option<PathBuf>) -> Self {
        Self { folder }
    }

    pub fn of_this_pc() -> Self {
        let folder = registry::user_text(r"Software\Valve\Steam", "SteamPath");
        Self::new(folder.map(PathBuf::from))
    }
}

impl LauncherSource for SteamSource {
    fn kind(&self) -> SourceKind {
        SourceKind::Steam
    }

    fn check(&self) -> (Vec<CheckEntry>, Option<CheckError>) {
        let Some(steam) = &self.folder else {
            return (Vec::new(), None);
        };
        let info = AppInfo::read(&steam.join(APP_INFO)).unwrap_or_default();
        let entries = libraries(steam)
            .iter()
            .flat_map(|library| games(library, &info))
            .collect();
        (entries, None)
    }
}

/// Every drive can have a library of its own.
fn libraries(steam: &Path) -> Vec<PathBuf> {
    let folders = fs::read_to_string(steam.join(LIBRARIES))
        .ok()
        .and_then(|text| Node::parse(&text))
        .unwrap_or_default();
    folders
        .children("libraryfolders")
        .filter_map(|library| library.text("path").map(PathBuf::from))
        .collect()
}

fn games(library: &Path, info: &AppInfo) -> Vec<CheckEntry> {
    let folder = library.join("steamapps");
    fs::read_dir(&folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.starts_with("appmanifest_") && name.ends_with(".acf")
        })
        .filter_map(|entry| Node::parse(&fs::read_to_string(entry.path()).ok()?))
        .filter_map(|manifest| describe(manifest.child("AppState")?, &folder, info))
        .collect()
}

fn describe(game: &Node, folder: &Path, info: &AppInfo) -> Option<CheckEntry> {
    let id = game.text("appid").filter(|id| *id != REDISTRIBUTABLES)?;
    let installed = game.text("buildid")?;
    let label = |build: &str| format!("Build {build}");
    Some(CheckEntry {
        name: game.text("name")?.to_owned(),
        source: SourceKind::Steam,
        package: Some(id.to_owned()),
        path: game
            .text("installdir")
            .map(|name| folder.join("common").join(name).components().collect()),
        installed: Some(label(installed)),
        status: match newest_build(game, id, info) {
            Newest::Build(build) if build != installed => UpdateStatus::Outdated {
                latest: Some(label(&build)),
                major: false,
            },
            Newest::Build(_) => UpdateStatus::UpToDate,
            Newest::SomethingNew => UpdateStatus::Outdated {
                latest: None,
                major: false,
            },
            Newest::Unknown => UpdateStatus::unknown(Reason::NoSteamBuild),
        },
    })
}

enum Newest {
    Build(String),
    /// Steam wants to update without having decided for a build yet. This can
    /// also be new content for the same build.
    SomethingNew,
    Unknown,
}

fn newest_build(game: &Node, id: &str, info: &AppInfo) -> Newest {
    let installed = game.text("buildid");
    let branch = game
        .child("UserConfig")
        .and_then(|config| config.text("BetaKey"))
        .filter(|branch| !branch.is_empty())
        .unwrap_or(DEFAULT_BRANCH);
    let known = id.parse().ok().and_then(|id| info.build(id, branch));
    let flags: u64 = game
        .text("StateFlags")
        .and_then(|flags| flags.parse().ok())
        .unwrap_or_default();
    if flags & UPDATE_REQUIRED == 0 {
        return known.map_or(Newest::Unknown, |build| Newest::Build(build.to_owned()));
    }
    let target = game.text("TargetBuildID");
    [known, target]
        .into_iter()
        .flatten()
        .find(|build| *build != "0" && Some(*build) != installed)
        .map_or(Newest::SomethingNew, |build| {
            Newest::Build(build.to_owned())
        })
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    fn manifest(id: &str, flags: u32, build: &str, target: &str, branch: &str) -> String {
        format!(
            r#""AppState" {{ "appid" "{id}" "name" "Game {id}" "StateFlags" "{flags}"
                "installdir" "Folder {id}" "buildid" "{build}" "TargetBuildID" "{target}"
                "UserConfig" {{ "BetaKey" "{branch}" }} }}"#
        )
    }

    /// Two libraries like on a PC with a second drive.
    fn steam() -> TempDir {
        let steam = TempDir::new().unwrap();
        let second = steam.path().join("second");
        for (library, manifests) in [
            (
                steam.path(),
                vec![
                    ("228980", 4, "1", "0", ""),
                    ("10", 4, "100", "0", ""),
                    ("11", 6, "100", "105", ""),
                    ("12", 6, "100", "0", ""),
                ],
            ),
            (
                &second,
                vec![("20", 4, "100", "0", "beta"), ("21", 4, "100", "0", "")],
            ),
        ] {
            fs::create_dir_all(library.join("steamapps")).unwrap();
            for (id, flags, build, target, branch) in manifests {
                fs::write(
                    library.join(format!("steamapps/appmanifest_{id}.acf")),
                    manifest(id, flags, build, target, branch),
                )
                .unwrap();
            }
        }
        let path = |folder: &Path| folder.to_string_lossy().replace('\\', r"\\");
        let libraries = format!(
            r#""libraryfolders" {{ "0" {{ "path" "{}" }} "1" {{ "path" "{}" }} }}"#,
            path(steam.path()),
            path(&second)
        );
        fs::write(steam.path().join(LIBRARIES), libraries).unwrap();
        fs::create_dir(steam.path().join("appcache")).unwrap();
        let info = app_info::testing::file(&[
            (10, &[("public", "100")]),
            (20, &[("public", "100"), ("beta", "120")]),
        ]);
        fs::write(steam.path().join(APP_INFO), info).unwrap();
        steam
    }

    #[test]
    fn games_of_all_libraries_are_checked() {
        let steam = steam();
        let source = SteamSource::new(Some(steam.path().to_owned()));
        let (mut entries, error) = source.check();
        assert!(error.is_none());
        entries.sort_by(|a, b| a.package.cmp(&b.package));
        let outdated = |latest: Option<&str>| UpdateStatus::Outdated {
            latest: latest.map(str::to_owned),
            major: false,
        };
        let found: Vec<_> = entries
            .iter()
            .map(|entry| (entry.name.as_str(), entry.status.clone()))
            .collect();
        let expected = [
            ("Game 10", UpdateStatus::UpToDate),
            ("Game 11", outdated(Some("Build 105"))),
            ("Game 12", outdated(None)),
            ("Game 20", outdated(Some("Build 120"))),
            ("Game 21", UpdateStatus::unknown(Reason::NoSteamBuild)),
        ];
        assert_eq!(found, expected);
        let folder = steam.path().join(r"steamapps\common\Folder 10");
        assert_eq!(entries[0].path.as_deref(), Some(folder.as_path()));
    }

    #[test]
    fn missing_steam_is_no_problem() {
        let missing = SteamSource::new(Some(PathBuf::from("missing")));
        for source in [SteamSource::new(None), missing] {
            let (entries, error) = source.check();
            assert!(entries.is_empty() && error.is_none());
        }
    }
}
