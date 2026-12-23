//! Talks to the user through the terminal.

use std::io::{self, IsTerminal, Write};
use std::time::{Duration, Instant};

use anyhow::bail;
use yaumw_core::download::Progress;
use yaumw_core::fetch::FetchedFile;
use yaumw_core::install::Step;
use yaumw_core::tr;

use crate::processing::{Observer, describe};

const MEBIBYTE: u64 = 1024 * 1024;
const REFRESH_INTERVAL: Duration = Duration::from_millis(200);

pub struct Console {
    may_ask: bool,
    display: ProgressDisplay,
}

impl Console {
    pub fn new(may_ask: bool) -> Self {
        Self {
            may_ask,
            display: ProgressDisplay::new(),
        }
    }

    pub fn finish(&mut self) {
        self.display.finish();
    }
}

impl Observer for Console {
    fn step(&mut self, step: Step) {
        match step {
            Step::Downloading(progress) => self.display.update(progress),
            Step::Installing => self
                .display
                .show_now(tr!("Installing …", "Wird installiert …")),
            Step::Verifying => self.display.show_now(tr!("Verifying …", "Wird geprüft …")),
        }
    }

    fn fetched(&mut self, files: &[FetchedFile]) {
        self.display.finish();
        for file in files {
            println!("  {}\n  {}", file.path.display(), describe(file.proof));
        }
    }

    fn may_close(&mut self, program: &str) -> anyhow::Result<bool> {
        if self.may_ask {
            confirm(&tr!(
                "  {program} is running. Close it now?",
                "  {program} läuft gerade. Jetzt beenden?"
            ))
        } else {
            Ok(false)
        }
    }
}

/// Shows progress in a terminal and stays silent in log files.
struct ProgressDisplay {
    is_active: bool,
    last: Option<Instant>,
}

impl ProgressDisplay {
    fn new() -> Self {
        Self {
            is_active: io::stderr().is_terminal(),
            last: None,
        }
    }

    fn update(&mut self, progress: Progress) {
        let received = progress.received / MEBIBYTE;
        self.show(|| match progress.total {
            Some(total) => tr!(
                "{received} of {} MB",
                "{received} von {} MB",
                total / MEBIBYTE
            ),
            None => format!("{received} MB"),
        });
    }

    /// Unlike numbers, a new phase must not be skipped.
    fn show_now(&mut self, text: String) {
        self.last = None;
        self.show(|| text);
    }

    fn show(&mut self, text: impl FnOnce() -> String) {
        let is_recent = self
            .last
            .is_some_and(|last| last.elapsed() < REFRESH_INTERVAL);
        if !self.is_active || is_recent {
            return;
        }
        self.last = Some(Instant::now());
        eprint!("\r  {:<30}", text());
        // A failed flush only delays the display.
        let _ = io::stderr().flush();
    }

    fn finish(&mut self) {
        if self.last.take().is_some() {
            eprint!("\r{:40}\r", "");
        }
    }
}

/// Anything but a clear yes means no.
pub fn confirm(question: &str) -> anyhow::Result<bool> {
    if !io::stdin().is_terminal() {
        bail!(tr!(
            "Cannot ask without a terminal, see --yes",
            "Rückfrage ohne Terminal nicht möglich, siehe --yes"
        ));
    }
    print!("{}", tr!("{question} [y/N] ", "{question} [j/N] "));
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    Ok(is_yes(&answer))
}

fn is_yes(answer: &str) -> bool {
    ["j", "ja", "y", "yes"].contains(&answer.trim().to_lowercase().as_str())
}

pub fn print_warnings(warnings: &[String]) {
    for warning in warnings {
        eprintln!("{}", tr!("Warning: {warning}", "Warnung: {warning}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_clear_yes_counts() {
        assert!(is_yes("J\r\n"));
        assert!(is_yes("ja"));
        for answer in ["", "\n", "n", "nein", "jein", "vielleicht"] {
            assert!(!is_yes(answer), "{answer}");
        }
    }
}
