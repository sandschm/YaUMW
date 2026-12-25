//! The Windows Package Manager through its programming interface.
//!
//! Its command line prints tables that are translated and cut off, so they are
//! of no use here.

#[expect(
    clippy::undocumented_unsafe_blocks,
    dead_code,
    non_snake_case,
    non_upper_case_globals,
    reason = "generated, see winget/README.md"
)]
#[rustfmt::skip]
mod bindings;
pub mod command;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use thiserror::Error;
use windows::Win32::Foundation::REGDB_E_CLASSNOTREG;
use windows::Win32::System::Com::{
    CLSCTX_ALLOW_LOWER_TRUST_REGISTRATION, CLSCTX_LOCAL_SERVER, CoCreateInstance,
    CoIncrementMTAUsage,
};
use windows_collections::IVectorView;
use windows_core::imp::Type;
use windows_core::{GUID, HRESULT, HSTRING, Interface, RuntimeType};
use windows_future::{AsyncOperationProgressHandler, AsyncStatus, IAsyncOperationWithProgress};

use bindings::{
    CatalogPackage, CompareResult, CompositeSearchBehavior, ConnectResultStatus,
    CreateCompositePackageCatalogOptions, DownloadOptions, DownloadResultStatus,
    FindPackagesOptions, FindPackagesResultStatus, InstallOptions, InstallProgress, InstallResult,
    InstallResultStatus, PackageCatalog, PackageDownloadProgress, PackageFieldMatchOption,
    PackageInstallProgressState, PackageManager, PackageMatchField, PackageMatchFilter,
    PackageVersionId, PackageVersionInfo, PackageVersionMetadataField,
};

// Published in the manifest of the App Installer.
const PACKAGE_MANAGER: GUID = GUID::from_u128(0xC53A4F16_787E_42A4_B304_29EFFB4BF597);
const FIND_OPTIONS: GUID = GUID::from_u128(0x572DED96_9C60_4526_8F92_EE7D91D38C1A);
const COMPOSITE_OPTIONS: GUID = GUID::from_u128(0x526534B8_7E46_47C8_8416_B1685C327D37);
const INSTALL_OPTIONS: GUID = GUID::from_u128(0x1095F097_EB96_453B_B4E6_1613637F3B14);
const DOWNLOAD_OPTIONS: GUID = GUID::from_u128(0x4CBABE76_7322_4BE4_9CEA_2589A80682DC);
const MATCH_FILTER: GUID = GUID::from_u128(0xD02C9DAF_99DC_429C_B503_4E504E4AB000);

/// The server of winget is gone or does not start. This also happens while Windows
/// updates it.
const SERVER_LOST: [u32; 5] = [
    0x8001_0108,
    0x8007_06BA,
    0x8007_06BE,
    0x8007_0780,
    0x8008_0005,
];

/// The connection broke, so winget may have received the order nevertheless.
const CALL_FAILED: HRESULT = HRESULT(0x8007_06BE_u32.cast_signed());

/// Apps from the store are updated by the store, and searching it requires the
/// user to agree to its terms.
const STORE_CATALOG: &str = "msstore";
const MAX_OFFERS: u32 = 20;
const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// Why winget did not do what it was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    BlockedByPolicy,
    CatalogUnavailable,
    DownloadFailed,
    /// With the exit code of the installer.
    InstallerFailed(u32),
    NoApplicableInstaller,
    AgreementsRequired,
    Other(i32),
}

/// How far YaUMW has come with winget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    Connecting,
    Searching,
    /// Nothing has been changed up to here.
    Preparing,
    Starting,
    Running,
}

#[derive(Debug, Error)]
pub enum WingetError {
    #[error("winget is not installed")]
    NotInstalled,
    #[error("package {0} not found")]
    UnknownPackage(String),
    #[error("version {0} not found")]
    UnknownVersion(String),
    #[error("refused: {reason:?} ({code})")]
    Refused { reason: Refusal, code: HRESULT },
    #[error("{phase:?}: {error}")]
    Windows {
        phase: Phase,
        error: windows_core::Error,
    },
}

impl WingetError {
    fn during(self, phase: Phase) -> Self {
        match self {
            Self::Windows { error, .. } => Self::Windows { phase, error },
            other => other,
        }
    }

    /// Whether it is safe and useful to try the same again.
    pub fn may_pass(&self) -> bool {
        matches!(self, Self::Windows { phase, error }
            if *phase <= Phase::Preparing
                && SERVER_LOST.contains(&error.code().0.cast_unsigned()))
    }

    /// Whether the interface has failed before it could change anything.
    pub fn is_harmless(&self) -> bool {
        matches!(self, Self::Windows { phase, error }
            if *phase <= Phase::Preparing
                || (*phase == Phase::Starting && error.code() != CALL_FAILED))
    }
}

impl From<windows_core::Error> for WingetError {
    fn from(error: windows_core::Error) -> Self {
        if error.code() == REGDB_E_CLASSNOTREG {
            Self::NotInstalled
        } else {
            Self::Windows {
                phase: Phase::Connecting,
                error,
            }
        }
    }
}

/// An installed program as winget sees it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Package {
    /// The ID in the catalog, or a made-up one such as `ARP\Machine\X64\Name`.
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub installed: Option<String>,
    /// The newest version, if a catalog contains the program.
    pub latest: Option<String>,
    pub is_update_available: bool,
    pub location: Option<PathBuf>,
    /// Only for packaged apps, e.g. from the store.
    pub family_name: Option<String>,
}

/// A program in a catalog that may be the one that was searched for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Offer {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub latest: String,
    pub is_newer: bool,
}

/// How far a download or an installation is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub received: u64,
    /// Unknown until the download starts.
    pub total: Option<u64>,
    pub is_installing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Installed {
    pub needs_restart: bool,
}

/// A connection to the winget service of Windows.
#[derive(Debug)]
pub struct Winget {
    manager: PackageManager,
}

impl Winget {
    pub fn connect() -> Result<Self, WingetError> {
        // SAFETY: Keeps COM available for all threads until the program ends.
        unsafe { CoIncrementMTAUsage() }?;
        Ok(Self {
            manager: create(PACKAGE_MANAGER)?,
        })
    }

    /// Lists all installed programs and compares them with the catalogs.
    pub fn installed(&self) -> Result<Vec<Package>, WingetError> {
        during(Phase::Searching, || {
            let options: FindPackagesOptions = create(FIND_OPTIONS)?;
            find(
                &self.catalog(CompositeSearchBehavior::LocalCatalogs)?,
                &options,
            )?
            .iter()
            .map(describe)
            .collect()
        })
    }

    /// Looks a single program up again, e.g. after an installation.
    pub fn find(&self, id: &str) -> Result<Package, WingetError> {
        describe(&self.package(id)?)
    }

    pub fn upgrade(
        &self,
        id: &str,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<Installed, WingetError> {
        let package = self.package(id)?;
        let options = install_options(|options| options.SetAllowUpgradeToUnknownVersion(true))?;
        let operation = self
            .manager
            .UpgradePackageAsync(&package, &options)
            .map_err(|error| WingetError::from(error).during(Phase::Starting))?;
        finish_installation(&operation, on_progress).map_err(|error| error.during(Phase::Running))
    }

    /// Installs a particular version over the one that is there.
    pub fn install_version(
        &self,
        id: &str,
        version: &str,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<Installed, WingetError> {
        let package = self.package(id)?;
        let version = available_version(&package, version)?;
        let options = install_options(|options| {
            options.SetPackageVersionId(&version)?;
            // Without this winget refuses to go back to an older version.
            options.SetForce(true)
        })?;
        let operation = self
            .manager
            .InstallPackageAsync(&package, &options)
            .map_err(|error| WingetError::from(error).during(Phase::Starting))?;
        finish_installation(&operation, on_progress).map_err(|error| error.during(Phase::Running))
    }

    /// Whether the catalog still contains a version.
    pub fn offers_version(&self, id: &str, version: &str) -> Result<bool, WingetError> {
        match available_version(&self.package(id)?, version) {
            Ok(_) => Ok(true),
            Err(WingetError::UnknownVersion(_)) => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// Loads the installer of the newest version. winget compares it with the
    /// checksum in the catalog.
    pub fn download(
        &self,
        id: &str,
        folder: &Path,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<(), WingetError> {
        let package = match self.package(id) {
            // Programs that winget has not installed are only in its catalogs.
            Err(WingetError::UnknownPackage(_)) => self.package_from(
                CompositeSearchBehavior::RemotePackagesFromRemoteCatalogs,
                id,
            )?,
            package => package?,
        };
        let options: DownloadOptions = create(DOWNLOAD_OPTIONS)?;
        options.SetDownloadDirectory(&HSTRING::from(folder))?;
        let operation = self.manager.DownloadPackageAsync(&package, &options)?;
        let result = wait(&operation, |progress: PackageDownloadProgress| {
            on_progress(Progress {
                received: progress.BytesDownloaded,
                total: (progress.BytesRequired > 0).then_some(progress.BytesRequired),
                is_installing: false,
            });
        })?;
        let reason = match result.Status()? {
            DownloadResultStatus::Ok => return Ok(()),
            DownloadResultStatus::BlockedByPolicy => Refusal::BlockedByPolicy,
            DownloadResultStatus::CatalogError => Refusal::CatalogUnavailable,
            DownloadResultStatus::DownloadError => Refusal::DownloadFailed,
            DownloadResultStatus::NoApplicableInstallers => Refusal::NoApplicableInstaller,
            DownloadResultStatus::PackageAgreementsNotAccepted => Refusal::AgreementsRequired,
            other => Refusal::Other(other.0),
        };
        Err(WingetError::Refused {
            reason,
            code: result.ExtendedErrorCode()?,
        })
    }

    /// Searches the catalogs for a program that winget has not installed.
    /// `file` is the name of the program file without its extension.
    pub fn offers(&self, name: &str, file: &str, version: &str) -> Result<Vec<Offer>, WingetError> {
        during(Phase::Searching, || {
            let options: FindPackagesOptions = create(FIND_OPTIONS)?;
            options.SetResultLimit(MAX_OFFERS)?;
            // One of these has to fit.
            let selectors = options.Selectors()?;
            let option = PackageFieldMatchOption::EqualsCaseInsensitive;
            for (field, value) in [
                (PackageMatchField::Name, name),
                (PackageMatchField::Name, file),
                (PackageMatchField::Moniker, file),
            ] {
                selectors.Append(&filter(field, option, value)?)?;
            }
            let catalog =
                self.catalog(CompositeSearchBehavior::RemotePackagesFromRemoteCatalogs)?;
            find(&catalog, &options)?
                .iter()
                .map(|package| offer(package, version))
                .collect()
        })
    }

    /// The installed programs together with all catalogs of the user.
    fn catalog(&self, behavior: CompositeSearchBehavior) -> Result<PackageCatalog, WingetError> {
        let options: CreateCompositePackageCatalogOptions = create(COMPOSITE_OPTIONS)?;
        options.SetCompositeSearchBehavior(behavior)?;
        let catalogs = options.Catalogs()?;
        for catalog in items(&self.manager.GetPackageCatalogs()?)? {
            let info = catalog.Info()?;
            // Older versions of winget know no explicit catalogs.
            let is_explicit = info.Explicit().unwrap_or(false);
            if info.Name()? != STORE_CATALOG && !is_explicit {
                catalogs.Append(&catalog)?;
            }
        }
        let connection = self
            .manager
            .CreateCompositePackageCatalog(&options)?
            .Connect()?;
        if connection.Status()? == ConnectResultStatus::Ok {
            return Ok(connection.PackageCatalog()?);
        }
        Err(WingetError::Refused {
            reason: Refusal::CatalogUnavailable,
            code: connection.ExtendedErrorCode()?,
        })
    }

    fn package(&self, id: &str) -> Result<CatalogPackage, WingetError> {
        self.package_from(CompositeSearchBehavior::LocalCatalogs, id)
    }

    fn package_from(
        &self,
        behavior: CompositeSearchBehavior,
        id: &str,
    ) -> Result<CatalogPackage, WingetError> {
        during(Phase::Searching, || {
            let options: FindPackagesOptions = create(FIND_OPTIONS)?;
            let is_exact = PackageFieldMatchOption::Equals;
            options
                .Filters()?
                .Append(&filter(PackageMatchField::Id, is_exact, id)?)?;
            find(&self.catalog(behavior)?, &options)?
                .into_iter()
                .next()
                .ok_or_else(|| WingetError::UnknownPackage(id.to_owned()))
        })
    }
}

/// Runs a part of the work, so that its errors tell where it has stopped.
fn during<T>(
    phase: Phase,
    work: impl FnOnce() -> Result<T, WingetError>,
) -> Result<T, WingetError> {
    work().map_err(|error| error.during(phase))
}

fn filter(
    field: PackageMatchField,
    option: PackageFieldMatchOption,
    value: &str,
) -> Result<PackageMatchFilter, WingetError> {
    let filter: PackageMatchFilter = create(MATCH_FILTER)?;
    filter.SetField(field)?;
    filter.SetOption(option)?;
    filter.SetValue(&HSTRING::from(value))?;
    Ok(filter)
}

fn install_options(
    set: impl FnOnce(&InstallOptions) -> windows_core::Result<()>,
) -> Result<InstallOptions, WingetError> {
    during(Phase::Preparing, || {
        let options: InstallOptions = create(INSTALL_OPTIONS)?;
        set(&options)?;
        Ok(options)
    })
}

/// The objects live in a process of Windows itself. The usual way to create
/// them only works for packaged apps.
fn create<T: Interface>(class: GUID) -> Result<T, WingetError> {
    let context = CLSCTX_LOCAL_SERVER | CLSCTX_ALLOW_LOWER_TRUST_REGISTRATION;
    // SAFETY: COM is initialised by `Winget::connect`, and the type of the
    // result is checked by Windows.
    Ok(unsafe { CoCreateInstance(&class, None, context) }?)
}

fn find(
    catalog: &PackageCatalog,
    options: &FindPackagesOptions,
) -> Result<Vec<CatalogPackage>, WingetError> {
    let result = catalog.FindPackages(options)?;
    match result.Status()? {
        FindPackagesResultStatus::Ok => {}
        status => {
            return Err(WingetError::Refused {
                reason: match status {
                    FindPackagesResultStatus::BlockedByPolicy => Refusal::BlockedByPolicy,
                    _ => Refusal::CatalogUnavailable,
                },
                code: result.ExtendedErrorCode()?,
            });
        }
    }
    let mut packages = Vec::new();
    for found in items(&result.Matches()?)? {
        packages.push(found.CatalogPackage()?);
    }
    Ok(packages)
}

/// Copies a list. Its iterator is not available in other processes.
fn items<T: RuntimeType + 'static>(list: &IVectorView<T>) -> Result<Vec<T>, WingetError> {
    (0..list.Size()?)
        .map(|index| Ok(list.GetAt(index)?))
        .collect()
}

fn describe(package: &CatalogPackage) -> Result<Package, WingetError> {
    // Missing parts are reported as an error. They only mean "unknown".
    let installed = package.InstalledVersion().ok();
    let latest = package.DefaultInstallVersion().ok();
    let version = |info: &Option<PackageVersionInfo>| {
        info.as_ref()
            .and_then(|info| info.Version().ok())
            .map(|version| version.to_string_lossy())
            .filter(|version| !version.is_empty())
    };
    let metadata = |field| {
        installed
            .as_ref()
            .and_then(|info| info.GetMetadata(field).ok())
            .map(|text| text.to_string_lossy())
            .filter(|text| !text.is_empty())
    };
    Ok(Package {
        id: package.Id()?.to_string_lossy(),
        name: package.Name()?.to_string_lossy(),
        publisher: metadata(PackageVersionMetadataField::PublisherDisplayName).unwrap_or_default(),
        installed: version(&installed),
        latest: version(&latest),
        is_update_available: package.IsUpdateAvailable()?,
        location: metadata(PackageVersionMetadataField::InstalledLocation).map(PathBuf::from),
        family_name: installed
            .as_ref()
            .and_then(|info| info.PackageFamilyNames().ok()?.GetAt(0).ok())
            .map(|name| name.to_string_lossy()),
    })
}

fn offer(package: &CatalogPackage, version: &str) -> Result<Offer, WingetError> {
    let latest = package.DefaultInstallVersion()?;
    let comparison = latest.CompareToVersion(&HSTRING::from(version))?;
    Ok(Offer {
        id: package.Id()?.to_string_lossy(),
        name: package.Name()?.to_string_lossy(),
        publisher: latest.Publisher()?.to_string_lossy(),
        latest: latest.Version()?.to_string_lossy(),
        is_newer: comparison == CompareResult::Greater,
    })
}

fn available_version(
    package: &CatalogPackage,
    version: &str,
) -> Result<PackageVersionId, WingetError> {
    for available in items(&package.AvailableVersions()?)? {
        if available.Version()? == version {
            return Ok(available);
        }
    }
    Err(WingetError::UnknownVersion(version.to_owned()))
}

fn finish_installation(
    operation: &IAsyncOperationWithProgress<InstallResult, InstallProgress>,
    on_progress: &mut dyn FnMut(Progress),
) -> Result<Installed, WingetError> {
    let result = wait(operation, |progress: InstallProgress| {
        on_progress(Progress {
            received: progress.BytesDownloaded,
            total: (progress.BytesRequired > 0).then_some(progress.BytesRequired),
            is_installing: !matches!(
                progress.State,
                PackageInstallProgressState::Queued | PackageInstallProgressState::Downloading
            ),
        });
    })?;
    let reason = match result.Status()? {
        InstallResultStatus::Ok => {
            return Ok(Installed {
                needs_restart: result.RebootRequired()?,
            });
        }
        InstallResultStatus::BlockedByPolicy => Refusal::BlockedByPolicy,
        InstallResultStatus::CatalogError => Refusal::CatalogUnavailable,
        InstallResultStatus::DownloadError => Refusal::DownloadFailed,
        InstallResultStatus::InstallError => Refusal::InstallerFailed(result.InstallerErrorCode()?),
        InstallResultStatus::NoApplicableInstallers | InstallResultStatus::NoApplicableUpgrade => {
            Refusal::NoApplicableInstaller
        }
        InstallResultStatus::PackageAgreementsNotAccepted => Refusal::AgreementsRequired,
        other => Refusal::Other(other.0),
    };
    Err(WingetError::Refused {
        reason,
        code: result.ExtendedErrorCode()?,
    })
}

/// Reports progress on the calling thread until the operation has finished.
fn wait<R, P>(
    operation: &IAsyncOperationWithProgress<R, P>,
    mut on_progress: impl FnMut(P),
) -> Result<R, WingetError>
where
    R: RuntimeType + 'static,
    P: RuntimeType + for<'a> Type<Ref<'a> = P> + Send + 'static,
{
    let (sender, receiver) = mpsc::channel();
    // The work goes on without anybody watching, so this is no reason to stop.
    let _ = operation.SetProgress(&AsyncOperationProgressHandler::new(move |_, progress| {
        // Fails only after the operation has finished.
        let _ = sender.send(progress);
        Ok(())
    }));
    while operation.Status()? == AsyncStatus::Started {
        match receiver.recv_timeout(POLL_INTERVAL) {
            Ok(progress) => on_progress(progress),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => thread::sleep(POLL_INTERVAL),
        }
    }
    Ok(operation.GetResults()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(phase: Phase, code: u32) -> WingetError {
        let error = windows_core::Error::from_hresult(HRESULT(code.cast_signed()));
        WingetError::from(error).during(phase)
    }

    #[test]
    fn nothing_is_repeated_that_may_have_changed_something() {
        const DENIED: u32 = 0x8007_0005;
        for (error, may_pass, is_harmless) in [
            (error(Phase::Connecting, 0x8007_06BA), true, true),
            (error(Phase::Connecting, DENIED), false, true),
            (error(Phase::Starting, DENIED), false, true),
            (error(Phase::Starting, 0x8007_06BE), false, false),
            (error(Phase::Running, 0x8007_06BA), false, false),
            (WingetError::NotInstalled, false, false),
        ] {
            let result = (error.may_pass(), error.is_harmless());
            assert_eq!(result, (may_pass, is_harmless), "{error}");
        }
    }
}
