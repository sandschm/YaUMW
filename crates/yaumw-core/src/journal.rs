//! Keeps the log, so that earlier sessions can be looked up.

use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use chrono::Local;

/// How many lines are kept. This is enough for months.
pub const MAX_LINES: usize = 5000;
/// The file is only shortened when it has grown well beyond the limit.
const MAX_SIZE: u64 = 2 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct Journal {
    file: PathBuf,
}

impl Journal {
    pub fn new(file: impl Into<PathBuf>) -> Self {
        Self { file: file.into() }
    }

    pub fn file(&self) -> &Path {
        &self.file
    }

    /// Returns the newest lines in the order in which they were written.
    pub fn read(&self) -> io::Result<Vec<String>> {
        let data = match fs::read(&self.file) {
            Ok(data) => data,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        // A damaged character must not hide everything else.
        let text = String::from_utf8_lossy(&data);
        let mut lines = VecDeque::new();
        for line in text.lines() {
            if lines.len() == MAX_LINES {
                lines.pop_front();
            }
            lines.push_back(line.to_owned());
        }
        let lines: Vec<String> = lines.into();
        if data.len() as u64 > MAX_SIZE {
            fs::write(&self.file, lines.join("\n") + "\n")?;
        }
        Ok(lines)
    }

    /// Writes a line right away, so that it survives a crash.
    pub fn write(&self, line: &str) -> io::Result<()> {
        if let Some(folder) = self.file.parent() {
            fs::create_dir_all(folder)?;
        }
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file)?
            .write_all(format!("{line}\n").as_bytes())
    }
}

/// Puts the time in front of a text and keeps it on a single line.
pub fn stamped(text: &str) -> String {
    let words: Vec<&str> = text.split(['\r', '\n']).map(str::trim).collect();
    let time = Local::now().format("%Y-%m-%d %H:%M:%S");
    format!("{time}  {}", words.join(" ").trim())
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    #[test]
    fn lines_survive_a_restart() {
        let folder = TempDir::new().unwrap();
        let file = folder.path().join("YaUMW/log.txt");
        assert!(Journal::new(&file).read().unwrap().is_empty());
        Journal::new(&file).write("erste Prüfung").unwrap();
        Journal::new(&file).write("second").unwrap();
        assert_eq!(
            Journal::new(&file).read().unwrap(),
            ["erste Prüfung", "second"]
        );
    }

    #[test]
    fn only_the_newest_lines_of_a_huge_file_are_kept() {
        let folder = TempDir::new().unwrap();
        let journal = Journal::new(folder.path().join("log.txt"));
        let line = "x".repeat(500);
        let lines: Vec<String> = (0..MAX_LINES + 10).map(|n| format!("{n} {line}")).collect();
        fs::write(journal.file(), lines.join("\n") + "\n").unwrap();
        let kept = journal.read().unwrap();
        assert_eq!(kept.len(), MAX_LINES);
        assert!(kept[0].starts_with("10 "));
        assert_eq!(journal.read().unwrap(), kept);
    }

    #[test]
    fn texts_of_several_lines_become_one() {
        let line = stamped("one\r\ntwo\n");
        assert!(
            line.ends_with("  one  two") && !line.contains('\n'),
            "{line}"
        );
    }
}
