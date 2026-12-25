//! Programs whose updates are releases on GitHub.

use std::sync::Arc;
use std::thread;

use crate::check::{AppSource, CheckError, Reason, SourceKind, UpdateStatus};
use crate::github::{Release, Repositories};
use crate::http::TextFetcher;
use crate::version;
use crate::winget::Package;

pub struct GitHubSource {
    repositories: Repositories,
    fetcher: Arc<dyn TextFetcher>,
}

impl GitHubSource {
    pub fn new(repositories: Repositories, fetcher: Arc<dyn TextFetcher>) -> Self {
        Self {
            repositories,
            fetcher,
        }
    }

    fn repository(&self, package: &Package) -> Option<&str> {
        let known = || {
            // winget is the better source, since it installs without questions.
            let is_orphan = package.latest.is_none();
            Repositories::known(&package.name, &package.publisher).filter(|_| is_orphan)
        };
        self.repositories.chosen(&package.name).or_else(known)
    }

    fn status(&self, package: &Package) -> UpdateStatus {
        let Some(repository) = self.repository(package) else {
            return UpdateStatus::unknown(Reason::NoSource);
        };
        let Some(installed) = package.installed.as_deref() else {
            return UpdateStatus::unknown(Reason::NoInstalledVersion);
        };
        let release = match Release::latest(self.fetcher.as_ref(), repository) {
            Ok(release) => release,
            Err(error) if error.is_missing() => {
                return UpdateStatus::unknown(Reason::NoGitHubRelease);
            }
            Err(_) => return UpdateStatus::unknown(Reason::SourceUnreachable),
        };
        let latest = release.version();
        match latest.and_then(|latest| version::is_newer(latest, installed)) {
            Some(true) => UpdateStatus::Outdated {
                latest: latest.map(str::to_owned),
                major: version::is_major_update(Some(installed), latest),
            },
            Some(false) => UpdateStatus::UpToDate,
            None => UpdateStatus::unknown(Reason::NotComparable),
        }
    }
}

impl AppSource for GitHubSource {
    fn kind(&self) -> SourceKind {
        SourceKind::GitHub
    }

    fn claims(&self, package: &Package) -> bool {
        self.repository(package).is_some()
    }

    /// One missing repository says nothing about the others.
    fn check(&self, packages: &[&Package]) -> Result<Vec<UpdateStatus>, CheckError> {
        Ok(thread::scope(|scope| {
            let checks: Vec<_> = packages
                .iter()
                .map(|package| scope.spawn(|| self.status(package)))
                .collect();
            let unreachable = |_| UpdateStatus::unknown(Reason::SourceUnreachable);
            checks
                .into_iter()
                .map(|check| check.join().unwrap_or_else(unreachable))
                .collect()
        }))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::github::tests::RELEASE;
    use crate::http::HttpError;

    struct FixedAnswer;

    impl TextFetcher for FixedAnswer {
        fn fetch(&self, url: &str) -> Result<String, HttpError> {
            assert!(url.ends_with("/releases/latest"), "{url}");
            Ok(RELEASE.to_owned())
        }
    }

    fn package(name: &str, publisher: &str, installed: &str) -> Package {
        Package {
            name: name.to_owned(),
            publisher: publisher.to_owned(),
            installed: Some(installed.to_owned()),
            ..Package::default()
        }
    }

    #[test]
    fn releases_are_compared_with_what_is_installed() {
        let chosen = BTreeMap::from([("Tool".to_owned(), "x/tool".to_owned())]);
        let source = GitHubSource::new(Repositories::new(&chosen), Arc::new(FixedAnswer));
        let old = package("SpiegelClient", "Sandro Schmidt", "1.0.0");
        let current = package("Tool", "", "2.4");
        let odd = package("Tool", "", "beta");
        assert!(source.claims(&old) && source.claims(&current));
        assert!(!source.claims(&package("SpiegelClient", "Somebody", "1.0.0")));
        let outdated = UpdateStatus::Outdated {
            latest: Some("2.4.0".to_owned()),
            major: true,
        };
        let expected = [
            outdated,
            UpdateStatus::UpToDate,
            UpdateStatus::unknown(Reason::NotComparable),
        ];
        assert_eq!(source.check(&[&old, &current, &odd]).unwrap(), expected);
    }

    #[test]
    fn winget_comes_first_unless_the_user_has_decided() {
        let mut package = package("RustDesk", "RustDesk", "1.0");
        let known = GitHubSource::new(Repositories::default(), Arc::new(FixedAnswer));
        assert!(known.claims(&package));
        package.latest = Some("1.0".to_owned());
        assert!(!known.claims(&package));
        let chosen = BTreeMap::from([("rustdesk".to_owned(), "x/y".to_owned())]);
        let decided = GitHubSource::new(Repositories::new(&chosen), Arc::new(FixedAnswer));
        assert!(decided.claims(&package));
    }
}
