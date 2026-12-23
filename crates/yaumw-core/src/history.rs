//! Remembers what YaUMW has updated, so that the user can go back.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

/// One updated program. Each is a line of its own in the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub name: String,
    /// The ID of winget.
    pub package: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
    /// The version that was installed before.
    pub from: Option<String>,
    pub to: Option<String>,
    /// Seconds since 1970.
    pub time: i64,
}

impl Change {
    /// The version to go back to. winget writes `< 1.0` if it only knows a
    /// limit, which is no version that can be installed.
    pub fn previous(&self) -> Option<&str> {
        self.from
            .as_deref()
            .filter(|version| !version.starts_with(['<', '>']))
    }

    pub fn local_time(&self) -> Option<DateTime<Local>> {
        Some(DateTime::from_timestamp(self.time, 0)?.with_timezone(&Local))
    }
}

#[derive(Debug, Clone)]
pub struct History {
    file: PathBuf,
}

impl History {
    pub fn new(file: impl Into<PathBuf>) -> Self {
        Self { file: file.into() }
    }

    pub fn record(&self, change: &Change) -> io::Result<()> {
        if let Some(folder) = self.file.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut line = serde_json::to_string(change)?;
        line.push('\n');
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file)?
            .write_all(line.as_bytes())
    }

    /// Returns the newest change first. Damaged lines are left out.
    pub fn changes(&self) -> io::Result<Vec<Change>> {
        let text = match fs::read_to_string(&self.file) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        Ok(text
            .lines()
            .rev()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    fn change(name: &str, from: Option<&str>) -> Change {
        Change {
            name: name.to_owned(),
            package: "x".to_owned(),
            path: None,
            from: from.map(str::to_owned),
            to: Some("2.0".to_owned()),
            time: 1_800_000_000,
        }
    }

    #[test]
    fn newest_change_comes_first_and_damage_is_skipped() {
        let folder = TempDir::new().unwrap();
        let file = folder.path().join("YaUMW/history.jsonl");
        let history = History::new(&file);
        assert_eq!(history.changes().unwrap(), []);
        history.record(&change("a", Some("1.0"))).unwrap();
        let mut text = fs::read_to_string(&file).unwrap();
        text.push_str("{broken\n");
        fs::write(&file, text).unwrap();
        history.record(&change("b", None)).unwrap();
        let expected = [change("b", None), change("a", Some("1.0"))];
        assert_eq!(history.changes().unwrap(), expected);
    }

    #[test]
    fn only_exact_versions_can_be_restored() {
        assert_eq!(change("a", Some("1.0")).previous(), Some("1.0"));
        assert_eq!(change("a", Some("< 175.4")).previous(), None);
        assert_eq!(change("a", None).previous(), None);
    }
}
