//! The `check` command.

use yaumw_core::check::{CheckEntry, Report, UpdateStatus};
use yaumw_core::tr;

use super::console::print_warnings;
use crate::wiring::Environment;

const NAME_WIDTH: usize = 36;
const VERSION_WIDTH: usize = 24;

pub fn run(all: bool, json: bool) -> anyhow::Result<()> {
    let report = Environment::load()?.check()?;
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        print_table(&report, all);
    }
    Ok(())
}

fn print_table(report: &Report, all: bool) {
    let visible = report
        .entries
        .iter()
        .filter(|entry| all || entry.status != UpdateStatus::UpToDate);
    let mut current_source = None;
    for entry in visible {
        if current_source != Some(entry.source) {
            println!("\n{}", entry.source);
            current_source = Some(entry.source);
        }
        println!(
            "  {} {} {}",
            cell(&entry.name, NAME_WIDTH),
            cell(entry.installed.as_deref().unwrap_or("-"), VERSION_WIDTH),
            describe(&entry.status)
        );
    }
    println!("\n{}", summary(&report.entries));
    print_warnings(&report.warnings);
}

/// Explains what the update leads to, or why there is none.
pub fn describe(status: &UpdateStatus) -> String {
    match status {
        UpdateStatus::UpToDate => tr!("up to date", "aktuell"),
        UpdateStatus::Outdated { latest, major } => {
            let latest = latest
                .clone()
                .unwrap_or_else(|| tr!("newer version", "neuere Version"));
            if *major {
                tr!(
                    "-> {latest} (new major version)",
                    "-> {latest} (neue Hauptversion)"
                )
            } else {
                format!("-> {latest}")
            }
        }
        UpdateStatus::Unknown { reason } => format!("? {reason}"),
    }
}

fn summary(entries: &[CheckEntry]) -> String {
    let count = |matches: fn(&UpdateStatus) -> bool| {
        entries
            .iter()
            .filter(|entry| matches(&entry.status))
            .count()
    };
    tr!(
        "{} checked: {} with an update, {} up to date, {} unclear",
        "{} geprüft: {} mit Update, {} aktuell, {} unklar",
        entries.len(),
        count(|status| matches!(status, UpdateStatus::Outdated { .. })),
        count(|status| matches!(status, UpdateStatus::UpToDate)),
        count(|status| matches!(status, UpdateStatus::Unknown { .. })),
    )
}

/// Pads or shortens a text to exactly `width` characters.
pub fn cell(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        format!("{text:<width$}")
    } else {
        text.chars().take(width - 1).chain(['…']).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_have_a_fixed_width() {
        assert_eq!(cell("Dig®", 6), "Dig®  ");
        assert_eq!(cell("Indiana Jones", 6), "India…");
    }

    #[test]
    fn updates_without_a_version_are_described() {
        let status = UpdateStatus::Outdated {
            latest: None,
            major: false,
        };
        assert_eq!(describe(&status), "-> newer version");
    }
}
