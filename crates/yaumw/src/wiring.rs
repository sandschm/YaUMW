//! Connects the parts of the core library for this PC.

use std::env;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::Context;
use directories::{BaseDirs, UserDirs};
use yaumw_core::account::epic::EpicClient;
use yaumw_core::account::gog::GogClient;
use yaumw_core::account::{Service, Session};
use yaumw_core::check::{CheckEntry, Report, SourceKind, UpdateChecker};
use yaumw_core::download::{Downloader, HttpSource};
use yaumw_core::fetch::{GitHubFiles, GogFiles, UpdateFetcher, WingetFiles};
use yaumw_core::github::Repositories;
use yaumw_core::history::History;
use yaumw_core::http::{HttpFetcher, TextFetcher};
use yaumw_core::i18n::Language;
use yaumw_core::install::{
    FolderHandover, GitHubInstaller, GogInstaller, LauncherHandover, SystemOpener, UpdateInstaller,
    WingetInstaller, program_folder,
};
use yaumw_core::inventory;
use yaumw_core::journal::Journal;
use yaumw_core::portable::PortableSource;
use yaumw_core::secrets::CredentialStore;
use yaumw_core::settings::Settings;
use yaumw_core::sources::{
    ComponentSource, EpicSource, GitHubSource, GogSource, SignedInLibrary, SteamSource,
    StoreSource, ToolboxSource, UbisoftSource, WingetSource, installed_game,
};
use yaumw_core::tr;
use yaumw_core::winget::{PackageManager, SystemPackageManager};

const FOLDER: &str = "YaUMW";
const EPIC_MANIFESTS: &str = r"Epic\EpicGamesLauncher\Data\Manifests";
const TOOLBOX: &str = r"JetBrains\Toolbox";
/// Addresses and pages on which the launchers show their updates.
const STORE_UPDATES: &str = "ms-windows-store://downloadsandupdates";
const STEAM_DOWNLOADS: &str = "steam://open/downloads";
const EPIC_LAUNCHER: &str = "com.epicgames.launcher://";

/// Everything that checks and downloads have in common.
pub struct Environment {
    manager: Arc<dyn PackageManager>,
    fetcher: Arc<dyn TextFetcher>,
}

impl Environment {
    pub fn load() -> anyhow::Result<Self> {
        Ok(Self {
            manager: Arc::new(SystemPackageManager),
            fetcher: Arc::new(HttpFetcher::new()?),
        })
    }

    /// Games are still checked if winget or the store do not work.
    pub fn check(&self) -> anyhow::Result<Report> {
        let mut warnings = Vec::new();
        let store = StoreSource::of_this_pc()
            .map_err(|error| warnings.push(format!("{}: {error}", SourceKind::Store)))
            .ok();
        let packages = inventory::scan(self.manager.as_ref()).unwrap_or_else(|error| {
            warnings.push(format!("{}: {error}", SourceKind::Winget));
            Vec::new()
        });
        let mut report = self.checker(store)?.run(&packages);
        report.warnings.splice(0..0, warnings);
        without_known_programs(&mut report.entries);
        Ok(report)
    }

    /// The order of the app sources decides who is responsible for a program.
    fn checker(&self, store: Option<StoreSource>) -> anyhow::Result<UpdateChecker> {
        let toolbox = local_folder()?.join(TOOLBOX).join("state.json");
        let library = SignedInLibrary::new(EpicClient::new()?, session(Service::Epic)?);
        let repositories = Repositories::new(&settings()?.github);
        let mut checker = UpdateChecker::default()
            // What the user has assigned counts more than any other source.
            .with_apps(GitHubSource::new(repositories, self.fetcher.clone()))
            .with_apps(ToolboxSource::new(&toolbox))
            .with_apps(ComponentSource)
            // What the catalog of winget contains can be updated right here,
            // even if it came from the store.
            .with_apps(WingetSource)
            .with_launcher(SteamSource::of_this_pc())
            .with_launcher(GogSource::of_this_pc(self.fetcher.clone()))
            .with_launcher(UbisoftSource::of_this_pc());
        let folders = settings()?.program_folders;
        if !folders.is_empty() {
            checker = checker.with_launcher(PortableSource::new(folders, self.manager.clone()));
        }
        if let Some(store) = store {
            checker = checker.with_apps(store);
        }
        if let Some(shared) = env::var_os("ProgramData") {
            let manifests = PathBuf::from(shared).join(EPIC_MANIFESTS);
            checker = checker.with_launcher(EpicSource::new(&manifests, library));
        }
        Ok(checker)
    }

    pub fn update_fetcher(&self, directory: PathBuf) -> anyhow::Result<UpdateFetcher> {
        let winget = WingetFiles::new(self.manager.clone(), &directory);
        let github = GitHubFiles::new(
            Repositories::new(&settings()?.github),
            self.fetcher.clone(),
            Downloader::new(HttpSource::new()?, &directory),
        );
        Ok(gog_fetcher(directory)?.with(winget).with(github))
    }

    pub fn update_installer(&self) -> anyhow::Result<UpdateInstaller> {
        let winget = self.winget_installer()?;
        let launcher =
            |kind, target: &str| LauncherHandover::new(kind, target.to_owned(), SystemOpener);
        let toolbox = local_folder()?
            .join(TOOLBOX)
            .join(r"bin\jetbrains-toolbox.exe");
        Ok(UpdateInstaller::default()
            .with(SourceKind::Winget, winget.clone())
            .with(SourceKind::Component, winget)
            .with(
                SourceKind::Gog,
                GogInstaller::new(SystemOpener, installed_game),
            )
            .with(SourceKind::GitHub, GitHubInstaller::default())
            .with(SourceKind::Folder, FolderHandover::new(SystemOpener))
            .with(
                SourceKind::Store,
                launcher(SourceKind::Store, STORE_UPDATES),
            )
            .with(
                SourceKind::Steam,
                launcher(SourceKind::Steam, STEAM_DOWNLOADS),
            )
            .with(SourceKind::Epic, launcher(SourceKind::Epic, EPIC_LAUNCHER))
            .with(
                SourceKind::JetBrainsToolbox,
                launcher(SourceKind::JetBrainsToolbox, &toolbox.to_string_lossy()),
            ))
    }

    pub fn winget_installer(&self) -> anyhow::Result<WingetInstaller> {
        Ok(WingetInstaller::new(self.manager.clone(), history()?))
    }
}

/// The chosen folders may also contain what a launcher or winget takes care of.
fn without_known_programs(entries: &mut Vec<CheckEntry>) {
    let known: Vec<PathBuf> = entries
        .iter()
        .filter(|entry| entry.source != SourceKind::Folder)
        .filter_map(|entry| program_folder(entry.path.as_deref()?).map(Path::to_owned))
        .collect();
    entries.retain(|entry| {
        let is_known = |path: &Path| {
            known
                .iter()
                .any(|folder| inventory::is_inside(path, folder))
        };
        entry.source != SourceKind::Folder || !entry.path.as_deref().is_some_and(is_known)
    });
}

pub fn journal() -> anyhow::Result<Journal> {
    Ok(Journal::new(settings_folder()?.join("log.txt")))
}

pub fn history() -> anyhow::Result<History> {
    Ok(History::new(settings_folder()?.join("history.jsonl")))
}

/// A fetcher that only knows GOG.
pub fn gog_fetcher(directory: PathBuf) -> anyhow::Result<UpdateFetcher> {
    let downloader = Downloader::new(HttpSource::new()?, directory);
    let files = GogFiles::new(GogClient::new()?, session(Service::Gog)?, downloader);
    Ok(UpdateFetcher::default().with(files))
}

/// Each service has one entry in the Credential Manager.
pub fn session(service: Service) -> anyhow::Result<Arc<Session>> {
    let store = CredentialStore::new(format!("YaUMW {service}"));
    Ok(Arc::new(match service {
        Service::Gog => Session::new(GogClient::new()?, store),
        Service::Epic => Session::new(EpicClient::new()?, store),
    }))
}

pub fn settings() -> anyhow::Result<Settings> {
    Ok(Settings::load(&settings_file()?)?)
}

/// Keeps all other settings, which may have been changed elsewhere.
pub fn change_settings(change: impl FnOnce(&mut Settings)) -> anyhow::Result<Settings> {
    let mut settings = settings()?;
    change(&mut settings);
    settings.save(&settings_file()?)?;
    Ok(settings)
}

pub fn system_language() -> Language {
    sys_locale::get_locale()
        .as_deref()
        .map_or_else(Language::default, Language::from_tag)
}

fn settings_file() -> anyhow::Result<PathBuf> {
    Ok(settings_folder()?.join("settings.toml"))
}

fn settings_folder() -> anyhow::Result<PathBuf> {
    Ok(base_directories()?.config_dir().join(FOLDER))
}

fn local_folder() -> anyhow::Result<PathBuf> {
    Ok(base_directories()?.data_local_dir().to_owned())
}

/// The folder from the settings, or `YaUMW` in the downloads of the user.
pub fn download_directory() -> anyhow::Result<PathBuf> {
    if let Some(directory) = settings()?.download_directory {
        return Ok(directory);
    }
    let directories = UserDirs::new()
        .with_context(|| tr!("Home folder not found", "Benutzerordner nicht gefunden"))?;
    let downloads = directories.download_dir().with_context(|| {
        tr!(
            "Downloads folder not found",
            "Download-Ordner nicht gefunden"
        )
    })?;
    Ok(downloads.join(FOLDER))
}

fn base_directories() -> anyhow::Result<BaseDirs> {
    BaseDirs::new().with_context(|| tr!("Home folder not found", "Benutzerordner nicht gefunden"))
}

#[cfg(test)]
mod tests {
    use yaumw_core::check::{Reason, UpdateStatus};

    use super::*;

    #[test]
    fn installed_programs_are_not_listed_twice() {
        let entry = |source, path: &str| CheckEntry {
            name: path.to_owned(),
            source,
            package: None,
            path: Some(PathBuf::from(path)),
            installed: None,
            status: UpdateStatus::unknown(Reason::NoSource),
        };
        let mut entries = vec![
            entry(SourceKind::Steam, r"D:\Games\Portal 2"),
            entry(SourceKind::Folder, r"D:\games\Portal 2\portal2.exe"),
            entry(SourceKind::Folder, r"D:\Games\Other\other.exe"),
        ];
        without_known_programs(&mut entries);
        let names: Vec<_> = entries.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(names, [r"D:\Games\Portal 2", r"D:\Games\Other\other.exe"]);
    }
}
