//! Apps from the Microsoft Store.

use std::collections::HashSet;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::Mutex;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde::Deserialize;
use yaumw_windows::packaged;

use crate::check::{AppSource, CheckError, SourceKind, UpdateStatus};
use crate::tr;
use crate::winget::Package;

/// Otherwise a black window would flash up.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const PAUSE: Duration = Duration::from_secs(5);
const MAX_DETAILS: usize = 300;

/// Knows for which apps the store has an update, by their family name.
pub trait StoreUpdates: Send + Sync {
    fn pending(&self) -> Result<Vec<String>, CheckError>;
}

/// The command line of the store, which is part of the store app.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemStore;

impl StoreUpdates for SystemStore {
    fn pending(&self) -> Result<Vec<String>, CheckError> {
        ask().or_else(|_| {
            // The store often needs a moment if it was not running before.
            thread::sleep(PAUSE);
            ask()
        })
    }
}

fn ask() -> Result<Vec<String>, CheckError> {
    // This only lists updates. It would take another option to apply them.
    let output = Command::new("store")
        .args(["updates", "--format", "jsonl"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| CheckError::Failed(error.to_string()))?;
    let text = String::from_utf8_lossy(&output.stdout);
    let errors = String::from_utf8_lossy(&output.stderr);
    parse(&text).map_err(|error| {
        let details = details(&text).or_else(|| details(&errors));
        let code = output.status.code().unwrap_or_default();
        CheckError::Failed(match details {
            Some(details) => format!("{error} ({code}: {details})"),
            None => format!("{error} ({code})"),
        })
    })
}

/// The last thing that the store has said. Older versions answer with a text for
/// people instead of data.
fn details(text: &str) -> Option<String> {
    let line = text
        .lines()
        .map(str::trim)
        .rfind(|line| line.contains(char::is_alphanumeric))?;
    Some(line.chars().take(MAX_DETAILS).collect())
}

#[derive(Deserialize)]
struct Line {
    #[serde(rename = "type")]
    kind: String,
    data: serde_json::Value,
}

/// Each line is an app or, at the end, the result of the whole search.
fn parse(text: &str) -> Result<Vec<String>, CheckError> {
    let mut families = Vec::new();
    for line in text.lines().filter(|line| line.starts_with('{')) {
        let line: Line = serde_json::from_str(line)?;
        let text = |name: &str| line.data.get(name).and_then(|value| value.as_str());
        match line.kind.as_str() {
            "item" => families.extend(text("packageId").map(str::to_owned)),
            "completed" if text("status") == Some("succeeded") => return Ok(families),
            _ => {}
        }
    }
    Err(CheckError::Failed(tr!(
        "The store did not finish its search. If this happens again, look for updates in the \
         Microsoft Store",
        "Der Store hat seine Suche nicht abgeschlossen. Passiert das wieder, suche im \
         Microsoft Store selbst nach Updates"
    )))
}

type Search = JoinHandle<Result<Vec<String>, CheckError>>;

pub struct StoreSource {
    /// Family names in lower case.
    families: HashSet<String>,
    search: Mutex<Option<Search>>,
}

impl StoreSource {
    /// Starts to search right away, since the store takes its time.
    pub fn new(families: Vec<String>, updates: impl StoreUpdates + 'static) -> Self {
        Self {
            families: families.iter().map(|name| name.to_lowercase()).collect(),
            search: Mutex::new(Some(thread::spawn(move || updates.pending()))),
        }
    }

    pub fn of_this_pc() -> Result<Self, CheckError> {
        let families =
            packaged::from_store().map_err(|error| CheckError::Failed(error.message()))?;
        Ok(Self::new(families, SystemStore))
    }
}

impl AppSource for StoreSource {
    fn kind(&self) -> SourceKind {
        SourceKind::Store
    }

    fn claims(&self, package: &Package) -> bool {
        package
            .family_name
            .as_ref()
            .is_some_and(|name| self.families.contains(&name.to_lowercase()))
    }

    fn check(&self, packages: &[&Package]) -> Result<Vec<UpdateStatus>, CheckError> {
        let interrupted =
            || CheckError::Failed(tr!("Request was interrupted", "Abfrage abgebrochen"));
        let search = self.search.lock().ok().and_then(|mut search| search.take());
        let pending: HashSet<String> = search
            .ok_or_else(interrupted)?
            .join()
            .map_err(|_| interrupted())??
            .iter()
            .map(|name| name.to_lowercase())
            .collect();
        let has_update = |package: &Package| {
            let name = package.family_name.as_deref().unwrap_or_default();
            pending.contains(&name.to_lowercase())
        };
        Ok(packages
            .iter()
            .map(|package| match has_update(package) {
                true => UpdateStatus::outdated(package),
                false => UpdateStatus::UpToDate,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWER: &str = r#"
{"type":"item","data":{"packageId":"Microsoft.WindowsTerminal_8wekyb3d8bbwe","displayName":"Windows-Terminal","status":"StoreUpdateAvailable"}}
{"type":"completed","data":{"status":"succeeded","count":1,"partial":false}}"#;

    struct FixedUpdates(&'static str);

    impl StoreUpdates for FixedUpdates {
        fn pending(&self) -> Result<Vec<String>, CheckError> {
            parse(self.0)
        }
    }

    fn app(family_name: &str) -> Package {
        Package {
            family_name: Some(family_name.to_owned()),
            ..Package::default()
        }
    }

    #[test]
    fn names_match_regardless_of_their_case() {
        let families = vec![
            "Microsoft.WindowsTerminal_8wekyb3d8bbwe".to_owned(),
            "Microsoft.Paint_8wekyb3d8bbwe".to_owned(),
        ];
        let source = StoreSource::new(families, FixedUpdates(ANSWER));
        let terminal = app("microsoft.windowsterminal_8wekyb3d8bbwe");
        let paint = app("microsoft.paint_8wekyb3d8bbwe");
        assert!(source.claims(&terminal) && source.claims(&paint));
        assert!(!source.claims(&app("claude_pzs8sxrjxfjjc")));
        assert!(!source.claims(&Package::default()));
        let expected = [
            UpdateStatus::Outdated {
                latest: None,
                major: false,
            },
            UpdateStatus::UpToDate,
        ];
        assert_eq!(source.check(&[&terminal, &paint]).unwrap(), expected);
    }

    #[test]
    fn unfinished_searches_are_not_mistaken_for_no_updates() {
        for text in [
            "",
            "{\"type\":\"completed\",\"data\":{\"status\":\"failed\"}}",
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn answers_for_people_are_passed_on() {
        let text = "Unknown option: --format

  Usage: store updates
-----
";
        assert_eq!(details(text).as_deref(), Some("Usage: store updates"));
        assert_eq!(
            details(
                " 
---"
            ),
            None
        );
    }
}
