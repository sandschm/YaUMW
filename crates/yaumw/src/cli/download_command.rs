//! The `download` and `folder` commands.

use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use yaumw_core::check::CheckEntry;
use yaumw_core::fetch::{Proof, UpdateFetcher};
use yaumw_core::install::Step;
use yaumw_core::tr;

use super::console::{Console, print_warnings};
use crate::processing::Observer;
use crate::selection::{self, Selection};
use crate::wiring::{self, Environment};

pub fn run(selection: &Selection, directory: Option<PathBuf>) -> anyhow::Result<()> {
    let directory = directory.map_or_else(wiring::download_directory, |path| absolute(&path))?;
    let environment = Environment::load()?;
    let fetcher = environment.update_fetcher(directory.clone())?;
    let report = environment.check()?;
    print_warnings(&report.warnings);
    let entries = if selection.all {
        let entries = selection::outdated(&report.entries, selection.major);
        let (available, skipped): (Vec<_>, Vec<_>) = entries
            .into_iter()
            .partition(|entry| fetcher.supports(entry.source));
        if !skipped.is_empty() {
            println!(
                "{}",
                tr!(
                    "{} updates can only be loaded by their store or launcher.",
                    "{} Updates kann nur ihr Store oder Launcher laden.",
                    skipped.len()
                )
            );
        }
        available
    } else {
        selection::by_names(&report.entries, &selection.names)?
    };
    let entries = selection::without_duplicates(entries);
    println!(
        "{}",
        tr!(
            "{} downloads to {}",
            "{} Downloads nach {}",
            entries.len(),
            directory.display()
        )
    );
    download(&fetcher, &entries)
}

/// Continues after a failure, so that one broken server stops nothing else.
pub fn download(fetcher: &UpdateFetcher, entries: &[&CheckEntry]) -> anyhow::Result<()> {
    let mut problems = 0;
    for entry in entries {
        println!("\n{}", entry.name);
        let mut console = Console::new(false);
        let result = fetcher.fetch(entry, &mut |progress| {
            console.step(Step::Downloading(progress));
        });
        console.finish();
        match result {
            Ok(files) => {
                console.fetched(&files);
                problems += files
                    .iter()
                    .filter(|file| file.proof == Proof::ForeignSignature)
                    .count();
            }
            Err(error) => {
                println!("{}", tr!("  Error: {error}", "  Fehler: {error}"));
                problems += 1;
            }
        }
    }
    if problems > 0 {
        bail!(tr!(
            "{problems} of {} downloads with problems",
            "{problems} von {} Downloads mit Problemen",
            entries.len()
        ));
    }
    Ok(())
}

/// Shows or changes the download folder.
pub fn folder(directory: Option<PathBuf>) -> anyhow::Result<()> {
    if let Some(directory) = directory {
        let directory = absolute(&directory)?;
        if directory.exists() && !directory.is_dir() {
            bail!(tr!(
                "{} is not a folder",
                "{} ist kein Ordner",
                directory.display()
            ));
        }
        wiring::change_settings(|settings| settings.download_directory = Some(directory))?;
    }
    println!("{}", wiring::download_directory()?.display());
    Ok(())
}

fn absolute(path: &Path) -> anyhow::Result<PathBuf> {
    std::path::absolute(path).with_context(|| tr!("Invalid folder", "Ungültiger Ordner"))
}
