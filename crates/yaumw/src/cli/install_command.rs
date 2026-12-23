//! The `install`, `history` and `restore` commands.

use anyhow::{Context, bail};
use yaumw_core::check::{CheckEntry, UpdateStatus};
use yaumw_core::install::{InstallOutcome, SystemRunningPrograms};
use yaumw_core::tr;

use super::check_command::{cell, describe};
use super::console::{Console, confirm, print_warnings};
use crate::processing::{Processor, restore as restore_version};
use crate::selection::{self, Selection};
use crate::wiring::{self, Environment};

const NAME_WIDTH: usize = 36;

pub fn install(selection: &Selection, yes: bool) -> anyhow::Result<()> {
    let environment = Environment::load()?;
    let report = environment.check()?;
    print_warnings(&report.warnings);
    let candidates = if selection.all {
        selection::outdated(&report.entries, selection.major)
    } else {
        selection::by_names(&report.entries, &selection.names)?
    };
    let entries: Vec<&CheckEntry> = candidates
        .into_iter()
        .filter(|entry| announce(entry))
        .collect();
    if entries.is_empty() {
        println!(
            "{}",
            tr!(
                "There is nothing to install.",
                "Es gibt nichts zu installieren."
            )
        );
        return Ok(());
    }
    let question = tr!(
        "Install {} updates?",
        "{} Updates installieren?",
        entries.len()
    );
    if !yes && !confirm(&question)? {
        print_cancelled();
        return Ok(());
    }

    let processor = Processor::new(
        environment.update_fetcher(wiring::download_directory()?)?,
        environment.update_installer()?,
        SystemRunningPrograms,
    );
    let mut problems = 0;
    for entry in &entries {
        println!("\n{}", entry.name);
        let mut console = Console::new(!yes);
        let result = processor.install(entry, &mut console);
        console.finish();
        match result {
            Ok(outcome) => {
                print_outcome(&outcome);
                if matches!(outcome, InstallOutcome::Unconfirmed { .. }) {
                    problems += 1;
                }
            }
            Err(error) => {
                println!(
                    "{}",
                    tr!("  Not installed: {error}", "  Nicht installiert: {error}")
                );
                problems += 1;
            }
        }
    }
    if problems > 0 {
        bail!(tr!(
            "{problems} of {} updates not installed or not confirmed",
            "{problems} von {} Updates nicht installiert oder nicht bestätigt",
            entries.len()
        ));
    }
    Ok(())
}

pub fn history() -> anyhow::Result<()> {
    let changes = wiring::history()?.changes()?;
    if changes.is_empty() {
        println!(
            "{}",
            tr!(
                "YaUMW has not updated anything yet.",
                "YaUMW hat noch nichts aktualisiert."
            )
        );
    }
    for change in changes {
        let time = change
            .local_time()
            .map(|time| time.format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_default();
        println!(
            "{time}  {} {} -> {}",
            cell(&change.name, NAME_WIDTH),
            change.from.as_deref().unwrap_or("-"),
            change.to.as_deref().unwrap_or("-")
        );
    }
    Ok(())
}

pub fn restore(name: &str, yes: bool) -> anyhow::Result<()> {
    let changes = wiring::history()?.changes()?;
    let change = changes
        .iter()
        .find(|change| {
            change.name.eq_ignore_ascii_case(name) || change.package.eq_ignore_ascii_case(name)
        })
        .with_context(|| {
            tr!(
                "The history contains no update of '{name}'",
                "Der Verlauf enthält kein Update von '{name}'"
            )
        })?;
    let version = change.previous().unwrap_or("-");
    let question = tr!(
        "Restore {} {version}?",
        "{} {version} zurückholen?",
        change.name
    );
    if !yes && !confirm(&question)? {
        print_cancelled();
        return Ok(());
    }
    let mut console = Console::new(!yes);
    let installer = Environment::load()?.winget_installer()?;
    let outcome = restore_version(&installer, &SystemRunningPrograms, change, &mut console);
    console.finish();
    let outcome = outcome?;
    print_outcome(&outcome);
    if matches!(outcome, InstallOutcome::Unconfirmed { .. }) {
        bail!(tr!(
            "{} was not restored for certain",
            "{} wurde nicht nachweislich zurückgeholt",
            change.name
        ));
    }
    Ok(())
}

/// Prints one line per program and reports whether there is something to
/// install.
fn announce(entry: &CheckEntry) -> bool {
    println!(
        "{} [{}]: {} {}",
        entry.name,
        entry.source,
        entry.installed.as_deref().unwrap_or("-"),
        describe(&entry.status)
    );
    matches!(entry.status, UpdateStatus::Outdated { .. })
}

fn print_outcome(outcome: &InstallOutcome) {
    match outcome {
        InstallOutcome::Installed { version, hint } => {
            let version = version.as_deref().unwrap_or("-");
            println!(
                "{}",
                tr!(
                    "  Installed and verified: Windows shows version {version}",
                    "  Installiert und geprüft: Windows zeigt Version {version}"
                )
            );
            if let Some(hint) = hint {
                println!("  {hint}");
            }
        }
        InstallOutcome::Unconfirmed { hint } => println!(
            "{}",
            tr!("  Not confirmed: {hint}", "  Nicht bestätigt: {hint}")
        ),
        InstallOutcome::HandedOver { hint } => println!("  {hint}"),
    }
}

fn print_cancelled() {
    println!(
        "{}",
        tr!(
            "Cancelled, nothing was changed.",
            "Abgebrochen, es wurde nichts verändert."
        )
    );
}
