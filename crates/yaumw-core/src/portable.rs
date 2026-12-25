//! Programs that were never installed, in folders that the user has chosen.
//!
//! Windows knows nothing about them. Their files tell what they are, and the
//! catalogs of winget tell whether there is something newer.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use yaumw_windows::file_version;

use crate::check::{CheckEntry, CheckError, LauncherSource, Reason, SourceKind, UpdateStatus};
use crate::tr;
use crate::version;
use crate::winget::{Offer, PackageManager};

/// Parts of file names of tools that come along with a program.
const HELPERS: [&str; 10] = [
    "crash", "helper", "install", "process", "redist", "report", "service", "setup", "unins",
    "updat",
];
/// Shorter names are part of too many others.
const MIN_LENGTH: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Program {
    name: String,
    company: Option<String>,
    version: Option<String>,
    file: PathBuf,
}

impl Program {
    fn new(file: PathBuf) -> Self {
        let details = file_version::read(&file);
        Self {
            name: details.product.unwrap_or_else(|| stem(&file)),
            company: details.company,
            version: details
                .product_version
                .as_deref()
                .and_then(tidy_version)
                .or_else(|| details.file_version.as_deref().and_then(tidy_version)),
            file,
        }
    }

    /// Only programs that are the same beyond doubt may be compared.
    fn find_in(&self, offers: Vec<Offer>) -> Option<Offer> {
        let (name, file) = (comparable(&self.name), comparable(&stem(&self.file)));
        let is_from = |offer: &Offer, company: &str| {
            is_part(&comparable(company), &comparable(&offer.publisher))
        };
        let (same, others): (Vec<_>, Vec<_>) = offers.into_iter().partition(|offer| {
            let company = self.company.as_deref();
            company.is_some_and(|company| is_from(offer, company))
        });
        // Catalogs often call the publisher differently, e.g. by the account on
        // GitHub. Then both names have to fit, and there may be no other offer.
        let is_named = |offer: &Offer| {
            let offered = comparable(&offer.name);
            offered.len() >= MIN_LENGTH && offered == name && file.starts_with(&offered)
        };
        let is_alone = same.is_empty() && others.len() == 1;
        let mut found = same.into_iter().chain(
            others
                .into_iter()
                .filter(|offer| is_alone && is_named(offer)),
        );
        let offer = found.next()?;
        found.all(|other| other.id == offer.id).then_some(offer)
    }
}

pub struct PortableSource {
    folders: Vec<PathBuf>,
    manager: Arc<dyn PackageManager>,
}

impl PortableSource {
    pub fn new(folders: Vec<PathBuf>, manager: Arc<dyn PackageManager>) -> Self {
        Self { folders, manager }
    }

    fn status(&self, program: &Program) -> Result<(Option<String>, UpdateStatus), CheckError> {
        let Some(installed) = &program.version else {
            return Ok((None, UpdateStatus::unknown(Reason::NoInstalledVersion)));
        };
        let offers = self
            .manager
            .offers(&program.name, &stem(&program.file), installed)
            .map_err(|error| CheckError::Failed(error.to_string()))?;
        Ok(match program.find_in(offers) {
            Some(offer) if offer.is_newer => {
                let status = UpdateStatus::Outdated {
                    major: version::is_major_update(Some(installed), Some(&offer.latest)),
                    latest: Some(offer.latest),
                };
                (Some(offer.id), status)
            }
            Some(offer) => (Some(offer.id), UpdateStatus::UpToDate),
            None => (None, UpdateStatus::unknown(Reason::NoSource)),
        })
    }
}

impl LauncherSource for PortableSource {
    fn kind(&self) -> SourceKind {
        SourceKind::Folder
    }

    fn check(&self) -> (Vec<CheckEntry>, Option<CheckError>) {
        let mut problem = None;
        let mut programs: Vec<Program> = Vec::new();
        for folder in &self.folders {
            match programs_in(folder) {
                Ok(found) => programs.extend(found.into_iter().map(Program::new)),
                Err(error) => {
                    let folder = folder.display();
                    problem = Some(CheckError::Failed(tr!(
                        "{folder} is not readable: {error}",
                        "{folder} ist nicht lesbar: {error}"
                    )));
                }
            }
        }
        // One folder can be part of another one.
        programs.sort_by(|a, b| a.file.cmp(&b.file));
        programs.dedup_by(|a, b| a.file == b.file);
        let mut is_reachable = true;
        let entries = programs
            .into_iter()
            .map(|program| {
                let unreachable = || (None, UpdateStatus::unknown(Reason::SourceUnreachable));
                let (package, status) = if is_reachable {
                    self.status(&program).unwrap_or_else(|error| {
                        is_reachable = false;
                        problem = Some(error);
                        unreachable()
                    })
                } else {
                    unreachable()
                };
                CheckEntry {
                    name: program.name,
                    source: SourceKind::Folder,
                    package,
                    path: Some(program.file),
                    installed: program.version,
                    status,
                }
            })
            .collect();
        (entries, problem)
    }
}

/// Expects one program per folder below `folder`. Program files right inside of
/// it are programs of their own, unless it is the folder of a single program.
fn programs_in(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    let (files, folders) = contents(folder)?;
    let name = file_name(folder);
    if let Some(program) = files.iter().find(|file| is_named_like(file, &name)) {
        return Ok(vec![program.clone()]);
    }
    let below = folders.iter().filter_map(|folder| main_program(folder));
    Ok(files
        .iter()
        .filter(|file| !is_helper(file))
        .cloned()
        .chain(below)
        .collect())
}

/// Some programs keep their files one level further down, e.g. in `bin`.
fn main_program(folder: &Path) -> Option<PathBuf> {
    // Folders without permission are left out, there may be many of them.
    let (mut files, folders) = contents(folder).ok()?;
    if files.is_empty() {
        let deeper = folders.iter().filter_map(|folder| contents(folder).ok());
        files = deeper.flat_map(|(files, _)| files).collect();
    }
    files.retain(|file| !is_helper(file));
    let name = file_name(folder);
    files.into_iter().max_by_key(|file| {
        let size = fs::metadata(file).map_or(0, |data| data.len());
        // The shortest of several similar names is the program itself.
        let fit = is_named_like(file, &name).then(|| usize::MAX - stem(file).len());
        (fit, size)
    })
}

/// Returns the program files and the folders inside of a folder.
fn contents(folder: &Path) -> std::io::Result<(Vec<PathBuf>, Vec<PathBuf>)> {
    let mut files = Vec::new();
    let mut folders = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        // Links are not followed, since they may lead in circles.
        let kind = entry.file_type()?;
        if kind.is_dir() {
            folders.push(path);
        } else if path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
        {
            files.push(path);
        }
    }
    files.sort();
    folders.sort();
    Ok((files, folders))
}

/// Folders often carry a version as well, such as `rufus-4.9`.
fn is_named_like(file: &Path, folder: &str) -> bool {
    let name = comparable(&stem(file));
    name.len() >= MIN_LENGTH && !is_helper(file) && comparable(folder).starts_with(&name)
}

fn is_helper(file: &Path) -> bool {
    let name = stem(file).to_lowercase();
    HELPERS.iter().any(|part| name.contains(part))
}

fn stem(file: &Path) -> String {
    file.file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn comparable(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// `Akeo Consulting` and `Akeo` are the same publisher.
fn is_part(a: &str, b: &str) -> bool {
    a.len().min(b.len()) >= MIN_LENGTH && (a.contains(b) || b.contains(a))
}

/// Makes `1.3.3` of `1.3.3+e2143d4` and `1.0.0.1` of `1, 0, 0, 1`.
fn tidy_version(text: &str) -> Option<String> {
    let text = text.replace(", ", ".").replace(',', ".");
    let version = text
        .trim_start_matches(['v', 'V'])
        .split(['+', ' '])
        .next()?;
    // Nobody has filled in anything but zeros.
    let is_real = version.starts_with(|c: char| c.is_ascii_digit())
        && version.contains(|c: char| ('1'..='9').contains(&c));
    is_real.then(|| version.to_owned())
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::winget::testing::FakeManager;

    fn create(root: &Path, files: &[(&str, usize)]) {
        for (file, size) in files {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "x".repeat(*size)).unwrap();
        }
    }

    fn found(folder: &Path) -> Vec<String> {
        let programs = programs_in(folder).unwrap();
        programs.iter().map(|file| file_name(file)).collect()
    }

    #[test]
    fn each_folder_is_one_program() {
        let folder = TempDir::new().unwrap();
        let root = folder.path().join("opt");
        create(
            &root,
            &[
                ("single.exe", 1),
                ("notes.txt", 1),
                // The name counts more than the size.
                ("yuzu/yuzu.exe", 5),
                ("yuzu/yuzu-cmd.exe", 9),
                ("yuzu/QtWebEngineProcess.exe", 9),
                ("rufus-4.9/rufus.exe", 1),
                ("nested/bin/tool.exe", 2),
                ("nested/bin/setup.exe", 9),
                ("empty/readme.txt", 1),
            ],
        );
        let expected = ["single.exe", "tool.exe", "rufus.exe", "yuzu.exe"];
        assert_eq!(found(&root), expected);
        // The folder of a program itself can be chosen as well.
        assert_eq!(found(&root.join("yuzu")), ["yuzu.exe"]);
    }

    #[test]
    fn versions_are_tidied() {
        for (text, expected) in [
            ("1.3.3+e2143d4", Some("1.3.3")),
            ("1, 0, 0, 1", Some("1.0.0.1")),
            ("3,0,24,0", Some("3.0.24.0")),
            ("v4.9 beta", Some("4.9")),
            ("0.0.0.0", None),
            ("dev", None),
        ] {
            assert_eq!(tidy_version(text).as_deref(), expected, "{text}");
        }
    }

    fn offer(id: &str, name: &str, publisher: &str) -> Offer {
        Offer {
            id: id.to_owned(),
            name: name.to_owned(),
            publisher: publisher.to_owned(),
            latest: "5.0".to_owned(),
            is_newer: true,
        }
    }

    #[test]
    fn only_the_same_program_is_offered() {
        let program = |company: Option<&str>| Program {
            name: "Rufus".to_owned(),
            company: company.map(str::to_owned),
            version: Some("4.9".to_owned()),
            file: PathBuf::from(r"C:\opt\rufus.exe"),
        };
        let real = || offer("Rufus.Rufus", "Rufus", "Akeo Consulting");
        let other = || offer("Other.Rufus", "Rufus", "Somebody");
        let id = |company, offers| program(company).find_in(offers).map(|offer| offer.id);
        let expected = Some("Rufus.Rufus".to_owned());
        assert_eq!(id(Some("Akeo"), vec![other(), real()]), expected);
        assert_eq!(id(None, vec![real()]), expected);
        assert_eq!(id(None, vec![real(), other()]), None);
        assert_eq!(id(Some("pbatard"), vec![real()]), expected);
        assert_eq!(id(Some("Nobody"), vec![real(), other()]), None);
        let renamed = offer("Rufus.Beta", "Rufus Beta", "Somebody");
        assert_eq!(id(Some("Nobody"), vec![renamed]), None);
    }

    #[test]
    fn programs_without_a_version_are_listed_but_not_judged() {
        let folder = TempDir::new().unwrap();
        create(folder.path(), &[("tool/tool.exe", 1)]);
        let folders = vec![folder.path().to_owned(), folder.path().join("missing")];
        let source = PortableSource::new(folders, Arc::new(FakeManager::default()));
        let (entries, problem) = source.check();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "tool");
        let unknown = UpdateStatus::unknown(Reason::NoInstalledVersion);
        assert_eq!(entries[0].status, unknown);
        assert!(problem.unwrap().to_string().contains("missing"));
    }

    #[test]
    fn newer_versions_are_found() {
        // A program of Windows, since the test needs real version details.
        let folder = TempDir::new().unwrap();
        fs::copy(
            r"C:\Windows\System32\where.exe",
            folder.path().join("where.exe"),
        )
        .unwrap();
        let manager = FakeManager {
            offers: vec![offer("Microsoft.Where", "Where", "Microsoft")],
            ..FakeManager::default()
        };
        let source = PortableSource::new(vec![folder.path().to_owned()], Arc::new(manager));
        let (entries, problem) = source.check();
        assert!(problem.is_none());
        assert_eq!(entries[0].package.as_deref(), Some("Microsoft.Where"));
        assert!(matches!(
            entries[0].status,
            UpdateStatus::Outdated { major: true, .. }
        ));
    }
}
