//! IDEs that are managed by JetBrains Toolbox.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::check::{AppSource, CheckError, Reason, SourceKind, UpdateStatus};
use crate::inventory::is_inside;
use crate::winget::Package;

#[derive(Debug, Default)]
pub struct ToolboxSource {
    folders: Vec<PathBuf>,
}

#[derive(Default, Deserialize)]
struct State {
    #[serde(default)]
    tools: Vec<Tool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Tool {
    install_location: PathBuf,
}

impl ToolboxSource {
    /// Without a readable state file nothing counts as managed by Toolbox.
    pub fn new(state_file: &Path) -> Self {
        let state: State = fs::read_to_string(state_file)
            .ok()
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default();
        Self {
            folders: state
                .tools
                .into_iter()
                .map(|tool| tool.install_location)
                .collect(),
        }
    }
}

impl AppSource for ToolboxSource {
    fn kind(&self) -> SourceKind {
        SourceKind::JetBrainsToolbox
    }

    fn claims(&self, package: &Package) -> bool {
        package.location.as_ref().is_some_and(|location| {
            self.folders
                .iter()
                .any(|folder| is_inside(location, folder))
        })
    }

    fn check(&self, packages: &[&Package]) -> Result<Vec<UpdateStatus>, CheckError> {
        let status = |package: &&Package| match package.latest {
            Some(_) => UpdateStatus::from_catalog(package),
            None => UpdateStatus::unknown(Reason::UpdatedByLauncher),
        };
        Ok(packages.iter().map(status).collect())
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    #[test]
    fn programs_of_toolbox_are_found_by_their_folder() {
        let folder = TempDir::new().unwrap();
        let state_file = folder.path().join("state.json");
        let state = r#"{"version":1,"tools":[{"toolId":"RustRover",
            "displayVersion":"2026.2.3","installLocation":"C:\\Tools\\RustRover"}]}"#;
        fs::write(&state_file, state).unwrap();
        let source = ToolboxSource::new(&state_file);
        let at = |location: &str| Package {
            location: Some(PathBuf::from(location)),
            ..Package::default()
        };
        assert!(source.claims(&at(r"c:\tools\rustrover\")));
        assert!(!source.claims(&at(r"C:\Tools")));
        assert!(!source.claims(&Package::default()));
        assert!(!ToolboxSource::new(Path::new("missing")).claims(&at(r"C:\Tools\RustRover")));
    }
}
