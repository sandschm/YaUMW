//! Games of Ubisoft Connect. It does not reveal whether there are updates.

use std::collections::HashSet;
use std::path::PathBuf;

use super::registry;
use crate::check::{CheckEntry, CheckError, LauncherSource, Reason, SourceKind, UpdateStatus};

const GAMES: &str = r"Ubisoft\Launcher\Installs";

#[derive(Debug, Clone, Default)]
pub struct UbisoftSource {
    /// Number and folder.
    games: Vec<(String, PathBuf)>,
}

impl UbisoftSource {
    pub fn new(games: Vec<(String, PathBuf)>) -> Self {
        Self { games }
    }

    pub fn of_this_pc() -> Self {
        let games = registry::entries(GAMES)
            .into_iter()
            .filter_map(|(id, key)| {
                let folder = key.get_string("InstallDir").ok()?;
                // Joins the parts again, since Ubisoft uses slashes.
                Some((id, PathBuf::from(folder).components().collect()))
            })
            .collect();
        Self::new(games)
    }
}

impl LauncherSource for UbisoftSource {
    fn kind(&self) -> SourceKind {
        SourceKind::Ubisoft
    }

    fn check(&self) -> (Vec<CheckEntry>, Option<CheckError>) {
        let mut folders = HashSet::new();
        let entries = self
            .games
            .iter()
            // Extensions share the folder with their game.
            .filter(|(_, folder)| folders.insert(folder.clone()))
            .map(|(id, folder)| CheckEntry {
                name: folder
                    .file_name()
                    .map_or_else(|| id.clone(), |name| name.to_string_lossy().into_owned()),
                source: SourceKind::Ubisoft,
                package: Some(id.clone()),
                path: Some(folder.clone()),
                installed: None,
                status: UpdateStatus::unknown(Reason::UpdatedByLauncher),
            })
            .collect();
        (entries, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions_are_not_listed_twice() {
        let source = UbisoftSource::new(vec![
            ("22".to_owned(), PathBuf::from(r"D:\Games\Anno 2070")),
            ("23".to_owned(), PathBuf::from(r"D:\Games\Anno 2070")),
        ]);
        let (entries, error) = source.check();
        assert!(error.is_none());
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "Anno 2070");
    }
}
