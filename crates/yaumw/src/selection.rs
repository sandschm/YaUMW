//! Finds the updates that the user asked for.

use std::collections::HashSet;
use std::path::Path;

use anyhow::{Context, bail};
use yaumw_core::check::{CheckEntry, UpdateStatus};
use yaumw_core::tr;

/// Which updates the user asked for.
pub struct Selection {
    pub names: Vec<String>,
    pub all: bool,
    pub major: bool,
}

pub fn outdated(entries: &[CheckEntry], with_major: bool) -> Vec<&CheckEntry> {
    entries
        .iter()
        .filter(|entry| match entry.status {
            UpdateStatus::Outdated { major, .. } => with_major || !major,
            _ => false,
        })
        .collect()
}

/// Accepts full paths, exact names and parts of a name, in this order. A program
/// that is installed twice is returned twice.
pub fn by_names<'a>(
    entries: &'a [CheckEntry],
    names: &[String],
) -> anyhow::Result<Vec<&'a CheckEntry>> {
    let mut selected = Vec::new();
    for name in names {
        let wanted = name.to_lowercase();
        let matching = |matches: &dyn Fn(&str) -> bool| -> Vec<&CheckEntry> {
            entries
                .iter()
                .filter(|entry| {
                    matches(&entry.name.to_lowercase())
                        || entry
                            .package
                            .as_deref()
                            .is_some_and(|package| matches(&package.to_lowercase()))
                })
                .collect()
        };
        let path = Path::new(name);
        if path.is_absolute() {
            let entry = entries
                .iter()
                .find(|entry| entry.path.as_deref() == Some(path))
                .with_context(|| {
                    tr!(
                        "{name} is not a known program",
                        "{name} ist kein bekanntes Programm"
                    )
                })?;
            selected.push(entry);
            continue;
        }
        let mut found = matching(&|candidate| candidate == wanted);
        if found.is_empty() {
            found = matching(&|candidate| candidate.contains(&wanted));
            let different = without_duplicates(found.clone());
            if different.len() > 1 {
                let names: Vec<&str> = different.iter().map(|entry| entry.name.as_str()).collect();
                bail!(tr!(
                    "'{name}' is ambiguous: {}",
                    "'{name}' ist nicht eindeutig: {}",
                    names.join(", ")
                ));
            }
        }
        if found.is_empty() {
            bail!(tr!(
                "'{name}' is not installed",
                "'{name}' ist nicht installiert"
            ));
        }
        selected.extend(found);
    }
    Ok(selected)
}

/// The same program can be installed twice, e.g. for one and for all users.
pub fn without_duplicates(entries: Vec<&CheckEntry>) -> Vec<&CheckEntry> {
    let mut seen = HashSet::new();
    entries
        .into_iter()
        .filter(|entry| match &entry.package {
            Some(package) => seen.insert((entry.source, package)),
            None => true,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use yaumw_core::check::SourceKind;

    use super::*;

    fn entry(name: &str, package: &str, major: Option<bool>) -> CheckEntry {
        CheckEntry {
            name: name.to_owned(),
            source: SourceKind::Winget,
            package: Some(package.to_owned()),
            path: None,
            installed: None,
            status: major.map_or(UpdateStatus::UpToDate, |major| UpdateStatus::Outdated {
                latest: Some("2".to_owned()),
                major,
            }),
        }
    }

    fn sample() -> Vec<CheckEntry> {
        let mut entries = vec![
            entry("Docker Desktop", "Docker.DockerDesktop", Some(false)),
            entry("Docker Toolbox", "Docker.DockerToolbox", None),
            entry("WinRAR", "winrar", Some(true)),
            entry("WinRAR", "winrar", Some(true)),
        ];
        entries[3].path = Some(PathBuf::from("C:/Tools/B"));
        entries
    }

    #[test]
    fn every_copy_of_a_program_is_found() {
        let entries = sample();
        for name in ["winrar", "winr"] {
            assert_eq!(by_names(&entries, &[name.to_owned()]).unwrap().len(), 2);
        }
    }

    fn selected(names: &[&str]) -> anyhow::Result<Vec<String>> {
        let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
        let entries = sample();
        let found = without_duplicates(by_names(&entries, &names)?);
        Ok(found.iter().map(|entry| entry.name.clone()).collect())
    }

    #[test]
    fn names_are_found_without_guessing() {
        assert_eq!(selected(&["winrar"]).unwrap(), ["WinRAR"]);
        assert_eq!(selected(&["winr"]).unwrap(), ["WinRAR"]);
        assert_eq!(
            selected(&["docker.dockerdesktop"]).unwrap(),
            ["Docker Desktop"]
        );
        assert_eq!(selected(&["C:/Tools/B"]).unwrap(), ["WinRAR"]);
        assert!(selected(&["C:/Tools/C"]).is_err());
        assert!(selected(&["dock"]).is_err());
        assert!(selected(&["unknown"]).is_err());
    }

    #[test]
    fn major_upgrades_have_to_be_requested() {
        assert_eq!(outdated(&sample(), false).len(), 1);
        assert_eq!(outdated(&sample(), true).len(), 3);
    }
}
