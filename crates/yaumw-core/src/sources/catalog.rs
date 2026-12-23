//! Programs that winget can update.

use crate::check::{AppSource, CheckError, SourceKind, UpdateStatus};
use crate::winget::Package;

/// Beginnings of IDs of parts that no user starts directly.
const COMPONENTS: [&str; 15] = [
    "CreativeTechnology.OpenAL",
    "EpicGames.EpicOnlineServices",
    "Microsoft.AppInstaller",
    "Microsoft.DirectX",
    "Microsoft.DotNet.",
    "Microsoft.EdgeWebView2Runtime",
    "Microsoft.GameInput",
    "Microsoft.UI.Xaml",
    "Microsoft.VCLibs",
    "Microsoft.VCRedist",
    "Microsoft.WindowsAppRuntime",
    "Microsoft.XNARedist",
    "Nvidia.PhysX",
    "OpenAL.OpenAL",
    "Python.Launcher",
];

#[derive(Debug, Clone, Copy, Default)]
pub struct WingetSource;

impl AppSource for WingetSource {
    fn kind(&self) -> SourceKind {
        SourceKind::Winget
    }

    fn claims(&self, package: &Package) -> bool {
        package.latest.is_some()
    }

    fn check(&self, packages: &[&Package]) -> Result<Vec<UpdateStatus>, CheckError> {
        Ok(packages
            .iter()
            .map(|package| UpdateStatus::from_catalog(package))
            .collect())
    }
}

/// The same for components, so that they do not get in the way of programs.
#[derive(Debug, Clone, Copy, Default)]
pub struct ComponentSource;

impl AppSource for ComponentSource {
    fn kind(&self) -> SourceKind {
        SourceKind::Component
    }

    fn claims(&self, package: &Package) -> bool {
        // SDKs are named like the runtimes, but developers care about them.
        WingetSource.claims(package)
            && COMPONENTS.iter().any(|part| package.id.starts_with(part))
            && !package.id.contains(".SDK.")
    }

    fn check(&self, packages: &[&Package]) -> Result<Vec<UpdateStatus>, CheckError> {
        WingetSource.check(packages)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components_are_told_apart_from_programs() {
        for (id, is_component) in [
            ("Microsoft.VCRedist.2015+.x64", true),
            ("Microsoft.DotNet.DesktopRuntime.10", true),
            ("Microsoft.DotNet.SDK.10", false),
            ("Microsoft.VisualStudioCode", false),
            ("Python.Python.3.12", false),
        ] {
            let mut package = Package {
                id: id.to_owned(),
                latest: Some("1".to_owned()),
                ..Package::default()
            };
            assert_eq!(ComponentSource.claims(&package), is_component, "{id}");
            assert!(WingetSource.claims(&package));
            package.latest = None;
            assert!(!ComponentSource.claims(&package) && !WingetSource.claims(&package));
        }
    }
}
