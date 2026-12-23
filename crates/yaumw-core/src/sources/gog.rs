//! GOG games. Checking for updates works without a sign-in.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;

use serde::Deserialize;

use super::registry;
use crate::check::{CheckEntry, CheckError, LauncherSource, Reason, SourceKind, UpdateStatus};
use crate::http::TextFetcher;
use crate::tr;

const GAMES: &str = r"GOG.com\Games";
const DEFAULT_LANGUAGE: &str = "en";
const BUILDS_URL: &str = "https://content-system.gog.com/products";

/// A game as its installer has registered it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GogGame {
    pub id: String,
    pub name: String,
    pub folder: PathBuf,
    pub version: Option<String>,
}

pub struct GogSource {
    games: Vec<GogGame>,
    fetcher: Arc<dyn TextFetcher>,
}

impl GogSource {
    pub fn new(games: Vec<GogGame>, fetcher: Arc<dyn TextFetcher>) -> Self {
        Self { games, fetcher }
    }

    pub fn of_this_pc(fetcher: Arc<dyn TextFetcher>) -> Self {
        Self::new(games(), fetcher)
    }

    fn status(&self, game: &GogGame) -> Result<UpdateStatus, CheckError> {
        let Some(installed_build) = info(game).and_then(|info| info.build_id) else {
            return Ok(UpdateStatus::unknown(Reason::GogGameUnreadable));
        };
        let url = format!("{BUILDS_URL}/{}/os/windows/builds?generation=2", game.id);
        let builds: Builds = serde_json::from_str(&self.fetcher.fetch(&url)?)?;
        // GOG lists the newest build first. Those with a branch are test versions.
        let newest = builds
            .items
            .into_iter()
            .find(|build| build.branch.is_none());
        Ok(match newest {
            Some(newest) if newest.build_id == installed_build => UpdateStatus::UpToDate,
            Some(newest) => UpdateStatus::Outdated {
                latest: newest
                    .version_name
                    .filter(|name| !name.is_empty())
                    .or(Some(newest.build_id)),
                major: false,
            },
            None => UpdateStatus::unknown(Reason::GogWithoutBuild),
        })
    }
}

/// The games that their installers have registered.
fn games() -> Vec<GogGame> {
    registry::entries(GAMES)
        .into_iter()
        .filter(|(_, key)| {
            // Extensions name the game they belong to.
            key.get_string("dependsOn")
                .map_or(true, |game| game.is_empty())
        })
        .filter_map(|(id, key)| {
            Some(GogGame {
                name: key.get_string("gameName").ok()?,
                folder: key.get_string("path").ok()?.into(),
                version: key.get_string("ver").ok(),
                id,
            })
        })
        .collect()
}

/// Tells whether an installer has changed a game.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GogState {
    pub build: Option<String>,
    pub version: Option<String>,
}

/// `package` is the number of the game, maybe followed by a language.
pub fn installed_game(package: &str) -> GogState {
    let id = package.split('/').next().unwrap_or(package);
    let game = games().into_iter().find(|game| game.id == id);
    game.map_or_else(GogState::default, |game| GogState {
        build: info(&game).and_then(|info| info.build_id),
        version: game.version,
    })
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Info {
    build_id: Option<String>,
    #[serde(default)]
    languages: Vec<String>,
}

#[derive(Deserialize)]
struct Builds {
    items: Vec<Build>,
}

#[derive(Deserialize)]
struct Build {
    build_id: String,
    version_name: Option<String>,
    branch: Option<String>,
}

fn info(game: &GogGame) -> Option<Info> {
    let file = game.folder.join(format!("goggame-{}.info", game.id));
    let json = fs::read_to_string(file).ok()?;
    serde_json::from_str(json.trim_start_matches('\u{feff}')).ok()
}

/// Number and language, so that a download fetches the same language again.
fn package(game: &GogGame) -> String {
    let languages = info(game).unwrap_or_default().languages;
    let language = languages.first().map_or(DEFAULT_LANGUAGE, |language| {
        language.split('-').next().unwrap_or(language)
    });
    format!("{}/{language}", game.id)
}

impl LauncherSource for GogSource {
    fn kind(&self) -> SourceKind {
        SourceKind::Gog
    }

    fn check(&self) -> (Vec<CheckEntry>, Option<CheckError>) {
        let results: Vec<_> = thread::scope(|scope| {
            let requests: Vec<_> = self
                .games
                .iter()
                .map(|game| scope.spawn(|| self.status(game)))
                .collect();
            requests
                .into_iter()
                .map(|request| {
                    request.join().unwrap_or_else(|_| {
                        let text = tr!("Request was interrupted", "Abfrage abgebrochen");
                        Err(CheckError::Failed(text))
                    })
                })
                .collect()
        });
        let mut problem = None;
        let entries = self
            .games
            .iter()
            .zip(results)
            .map(|(game, result)| CheckEntry {
                name: game.name.clone(),
                source: SourceKind::Gog,
                package: Some(package(game)),
                path: Some(game.folder.clone()),
                installed: game.version.clone(),
                status: result.unwrap_or_else(|error| {
                    problem = Some(error);
                    UpdateStatus::unknown(Reason::SourceUnreachable)
                }),
            })
            .collect();
        (entries, problem)
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::http::HttpError;

    struct FakeFetcher(&'static str);

    impl TextFetcher for FakeFetcher {
        fn fetch(&self, url: &str) -> Result<String, HttpError> {
            assert!(url.ends_with("/products/1/os/windows/builds?generation=2"));
            Ok(self.0.to_owned())
        }
    }

    fn check(info: &str, answer: &'static str) -> (CheckEntry, Option<CheckError>) {
        let folder = TempDir::new().unwrap();
        fs::write(folder.path().join("goggame-1.info"), info).unwrap();
        let game = GogGame {
            id: "1".to_owned(),
            name: "Demo".to_owned(),
            folder: folder.path().to_owned(),
            version: Some("1.3".to_owned()),
        };
        let source = GogSource::new(vec![game], Arc::new(FakeFetcher(answer)));
        let (mut entries, error) = source.check();
        (entries.remove(0), error)
    }

    #[test]
    fn build_numbers_decide() {
        let answer = r#"{"items":[{"build_id":"30","version_name":"2.0b","branch":"beta"},
            {"build_id":"20","version_name":"1.4","branch":null},{"build_id":"10"}]}"#;
        for (info, language, expected) in [
            (
                "\u{feff}{\"gameId\":\"1\",\"buildId\":\"20\"}",
                "en",
                UpdateStatus::UpToDate,
            ),
            (
                r#"{"gameId":"1","buildId":"10","languages":["de-DE"]}"#,
                "de",
                UpdateStatus::Outdated {
                    latest: Some("1.4".to_owned()),
                    major: false,
                },
            ),
            (
                r#"{"gameId":"1"}"#,
                "en",
                UpdateStatus::unknown(Reason::GogGameUnreadable),
            ),
        ] {
            let (entry, error) = check(info, answer);
            assert!(error.is_none());
            assert_eq!(entry.status, expected);
            assert_eq!(entry.package, Some(format!("1/{language}")));
        }
    }

    #[test]
    fn games_stay_listed_if_gog_answers_nonsense() {
        let (entry, error) = check(r#"{"buildId":"10"}"#, "<html>");
        assert_eq!(
            entry.status,
            UpdateStatus::unknown(Reason::SourceUnreachable)
        );
        assert!(error.is_some());
    }
}
