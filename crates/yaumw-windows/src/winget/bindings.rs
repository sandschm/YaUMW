#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AddPackageCatalogOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AddPackageCatalogOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for AddPackageCatalogOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAddPackageCatalogOptions>();
}
unsafe impl windows_core::Interface for AddPackageCatalogOptions {
    type Vtable = <IAddPackageCatalogOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAddPackageCatalogOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AddPackageCatalogOptions {
    const NAME: &'static str = "Microsoft.Management.Deployment.AddPackageCatalogOptions";
}
unsafe impl Send for AddPackageCatalogOptions {}
unsafe impl Sync for AddPackageCatalogOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AddPackageCatalogResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AddPackageCatalogResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for AddPackageCatalogResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAddPackageCatalogResult>();
}
unsafe impl windows_core::Interface for AddPackageCatalogResult {
    type Vtable = <IAddPackageCatalogResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAddPackageCatalogResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AddPackageCatalogResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.AddPackageCatalogResult";
}
unsafe impl Send for AddPackageCatalogResult {}
unsafe impl Sync for AddPackageCatalogResult {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthenticationArguments(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AuthenticationArguments,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for AuthenticationArguments {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAuthenticationArguments>();
}
unsafe impl windows_core::Interface for AuthenticationArguments {
    type Vtable = <IAuthenticationArguments as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAuthenticationArguments as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AuthenticationArguments {
    const NAME: &'static str = "Microsoft.Management.Deployment.AuthenticationArguments";
}
unsafe impl Send for AuthenticationArguments {}
unsafe impl Sync for AuthenticationArguments {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthenticationInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AuthenticationInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for AuthenticationInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAuthenticationInfo>();
}
unsafe impl windows_core::Interface for AuthenticationInfo {
    type Vtable = <IAuthenticationInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAuthenticationInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AuthenticationInfo {
    const NAME: &'static str = "Microsoft.Management.Deployment.AuthenticationInfo";
}
unsafe impl Send for AuthenticationInfo {}
unsafe impl Sync for AuthenticationInfo {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogPackage(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CatalogPackage,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CatalogPackage {
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Name(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Name)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn InstalledVersion(&self) -> windows_core::Result<PackageVersionInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InstalledVersion)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn AvailableVersions(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<PackageVersionId>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AvailableVersions)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn DefaultInstallVersion(&self) -> windows_core::Result<PackageVersionInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DefaultInstallVersion)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetPackageVersionInfo<P0>(
        &self,
        versionkey: P0,
    ) -> windows_core::Result<PackageVersionInfo>
    where
        P0: windows_core::Param<PackageVersionId>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetPackageVersionInfo)(
                windows_core::Interface::as_raw(self),
                versionkey.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn IsUpdateAvailable(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsUpdateAvailable)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CheckInstalledStatusAsync(
        &self,
        checktypes: InstalledStatusType,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CheckInstalledStatusResult>> {
        let this = &windows_core::Interface::cast::<ICatalogPackage2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CheckInstalledStatusAsync)(
                windows_core::Interface::as_raw(this),
                checktypes,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CheckInstalledStatus(
        &self,
        checktypes: InstalledStatusType,
    ) -> windows_core::Result<CheckInstalledStatusResult> {
        let this = &windows_core::Interface::cast::<ICatalogPackage2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CheckInstalledStatus)(
                windows_core::Interface::as_raw(this),
                checktypes,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CheckInstalledStatusAsync2(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CheckInstalledStatusResult>> {
        let this = &windows_core::Interface::cast::<ICatalogPackage2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CheckInstalledStatusAsync2)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CheckInstalledStatus2(&self) -> windows_core::Result<CheckInstalledStatusResult> {
        let this = &windows_core::Interface::cast::<ICatalogPackage2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CheckInstalledStatus2)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CatalogPriority(&self) -> windows_core::Result<i32> {
        let this = &windows_core::Interface::cast::<ICatalogPackage3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CatalogPriority)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
            .and_then(|r__: windows_reference::IReference<i32>| r__.Value())
        }
    }
}
impl windows_core::RuntimeType for CatalogPackage {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICatalogPackage>();
}
unsafe impl windows_core::Interface for CatalogPackage {
    type Vtable = <ICatalogPackage as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICatalogPackage as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CatalogPackage {
    const NAME: &'static str = "Microsoft.Management.Deployment.CatalogPackage";
}
unsafe impl Send for CatalogPackage {}
unsafe impl Sync for CatalogPackage {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogPackageMetadata(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CatalogPackageMetadata,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CatalogPackageMetadata {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICatalogPackageMetadata>();
}
unsafe impl windows_core::Interface for CatalogPackageMetadata {
    type Vtable = <ICatalogPackageMetadata as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICatalogPackageMetadata as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CatalogPackageMetadata {
    const NAME: &'static str = "Microsoft.Management.Deployment.CatalogPackageMetadata";
}
unsafe impl Send for CatalogPackageMetadata {}
unsafe impl Sync for CatalogPackageMetadata {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckInstalledStatusResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CheckInstalledStatusResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CheckInstalledStatusResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICheckInstalledStatusResult>();
}
unsafe impl windows_core::Interface for CheckInstalledStatusResult {
    type Vtable = <ICheckInstalledStatusResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICheckInstalledStatusResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CheckInstalledStatusResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.CheckInstalledStatusResult";
}
unsafe impl Send for CheckInstalledStatusResult {}
unsafe impl Sync for CheckInstalledStatusResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CompareResult(pub i32);
impl CompareResult {
    pub const Unknown: Self = Self(0);
    pub const Lesser: Self = Self(1);
    pub const Equal: Self = Self(2);
    pub const Greater: Self = Self(3);
}
impl windows_core::imp::TypeKind for CompareResult {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CompareResult {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.CompareResult;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.CompareResult",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CompositeSearchBehavior(pub i32);
impl CompositeSearchBehavior {
    pub const LocalCatalogs: Self = Self(0);
    pub const RemotePackagesFromRemoteCatalogs: Self = Self(1);
    pub const RemotePackagesFromAllCatalogs: Self = Self(2);
    pub const AllCatalogs: Self = Self(3);
}
impl windows_core::imp::TypeKind for CompositeSearchBehavior {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CompositeSearchBehavior {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.CompositeSearchBehavior;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.CompositeSearchBehavior",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConnectResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ConnectResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ConnectResult {
    pub fn Status(&self) -> windows_core::Result<ConnectResultStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PackageCatalog(&self) -> windows_core::Result<PackageCatalog> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageCatalog)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ExtendedErrorCode(&self) -> windows_core::Result<windows_core::HRESULT> {
        let this = &windows_core::Interface::cast::<IConnectResult2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ExtendedErrorCode)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for ConnectResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IConnectResult>();
}
unsafe impl windows_core::Interface for ConnectResult {
    type Vtable = <IConnectResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IConnectResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ConnectResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.ConnectResult";
}
unsafe impl Send for ConnectResult {}
unsafe impl Sync for ConnectResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ConnectResultStatus(pub i32);
impl ConnectResultStatus {
    pub const Ok: Self = Self(0);
    pub const CatalogError: Self = Self(1);
    pub const SourceAgreementsNotAccepted: Self = Self(2);
}
impl windows_core::imp::TypeKind for ConnectResultStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ConnectResultStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.ConnectResultStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.ConnectResultStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreateCompositePackageCatalogOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CreateCompositePackageCatalogOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CreateCompositePackageCatalogOptions {
    pub fn new() -> windows_core::Result<Self> {
        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
    }
    fn IActivationFactory<
        R,
        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            CreateCompositePackageCatalogOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn Catalogs(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<PackageCatalogReference>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Catalogs)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CompositeSearchBehavior(&self) -> windows_core::Result<CompositeSearchBehavior> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CompositeSearchBehavior)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCompositeSearchBehavior(
        &self,
        value: CompositeSearchBehavior,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCompositeSearchBehavior)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn InstalledScope(&self) -> windows_core::Result<PackageInstallScope> {
        let this = &windows_core::Interface::cast::<ICreateCompositePackageCatalogOptions2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).InstalledScope)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInstalledScope(&self, value: PackageInstallScope) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICreateCompositePackageCatalogOptions2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetInstalledScope)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for CreateCompositePackageCatalogOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICreateCompositePackageCatalogOptions>();
}
unsafe impl windows_core::Interface for CreateCompositePackageCatalogOptions {
    type Vtable = <ICreateCompositePackageCatalogOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICreateCompositePackageCatalogOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CreateCompositePackageCatalogOptions {
    const NAME: &'static str =
        "Microsoft.Management.Deployment.CreateCompositePackageCatalogOptions";
}
unsafe impl Send for CreateCompositePackageCatalogOptions {}
unsafe impl Sync for CreateCompositePackageCatalogOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DownloadOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DownloadOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl DownloadOptions {
    pub fn new() -> windows_core::Result<Self> {
        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
    }
    fn IActivationFactory<
        R,
        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            DownloadOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn PackageVersionId(&self) -> windows_core::Result<PackageVersionId> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageVersionId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetPackageVersionId<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<PackageVersionId>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetPackageVersionId)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn InstallerType(&self) -> windows_core::Result<PackageInstallerType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InstallerType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInstallerType(&self, value: PackageInstallerType) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetInstallerType)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Scope(&self) -> windows_core::Result<PackageInstallScope> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Scope)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetScope(&self, value: PackageInstallScope) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetScope)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Architecture(&self) -> windows_core::Result<ProcessorArchitecture> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Architecture)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetArchitecture(&self, value: ProcessorArchitecture) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetArchitecture)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Locale(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Locale)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetLocale(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetLocale)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn DownloadDirectory(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DownloadDirectory)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetDownloadDirectory(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDownloadDirectory)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn AllowHashMismatch(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowHashMismatch)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAllowHashMismatch(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAllowHashMismatch)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn SkipDependencies(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SkipDependencies)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetSkipDependencies(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetSkipDependencies)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn AcceptPackageAgreements(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AcceptPackageAgreements)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAcceptPackageAgreements(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAcceptPackageAgreements)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn CorrelationData(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CorrelationData)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetCorrelationData(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCorrelationData)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn AuthenticationArguments(&self) -> windows_core::Result<AuthenticationArguments> {
        let this = &windows_core::Interface::cast::<IDownloadOptions2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AuthenticationArguments)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetAuthenticationArguments<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<AuthenticationArguments>,
    {
        let this = &windows_core::Interface::cast::<IDownloadOptions2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAuthenticationArguments)(
                windows_core::Interface::as_raw(this),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn SkipMicrosoftStoreLicense(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IDownloadOptions3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SkipMicrosoftStoreLicense)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetSkipMicrosoftStoreLicense(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IDownloadOptions3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetSkipMicrosoftStoreLicense)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn Platform(&self) -> windows_core::Result<WindowsPlatform> {
        let this = &windows_core::Interface::cast::<IDownloadOptions3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Platform)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPlatform(&self, value: WindowsPlatform) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IDownloadOptions3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetPlatform)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn TargetOSVersion(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IDownloadOptions3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).TargetOSVersion)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetTargetOSVersion(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IDownloadOptions3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetTargetOSVersion)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for DownloadOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDownloadOptions>();
}
unsafe impl windows_core::Interface for DownloadOptions {
    type Vtable = <IDownloadOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDownloadOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DownloadOptions {
    const NAME: &'static str = "Microsoft.Management.Deployment.DownloadOptions";
}
unsafe impl Send for DownloadOptions {}
unsafe impl Sync for DownloadOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DownloadResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DownloadResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl DownloadResult {
    pub fn CorrelationData(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CorrelationData)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Status(&self) -> windows_core::Result<DownloadResultStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ExtendedErrorCode(&self) -> windows_core::Result<windows_core::HRESULT> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExtendedErrorCode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for DownloadResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDownloadResult>();
}
unsafe impl windows_core::Interface for DownloadResult {
    type Vtable = <IDownloadResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDownloadResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DownloadResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.DownloadResult";
}
unsafe impl Send for DownloadResult {}
unsafe impl Sync for DownloadResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DownloadResultStatus(pub i32);
impl DownloadResultStatus {
    pub const Ok: Self = Self(0);
    pub const BlockedByPolicy: Self = Self(1);
    pub const CatalogError: Self = Self(2);
    pub const InternalError: Self = Self(3);
    pub const InvalidOptions: Self = Self(4);
    pub const DownloadError: Self = Self(5);
    pub const ManifestError: Self = Self(6);
    pub const NoApplicableInstallers: Self = Self(7);
    pub const PackageAgreementsNotAccepted: Self = Self(8);
}
impl windows_core::imp::TypeKind for DownloadResultStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for DownloadResultStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.DownloadResultStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.DownloadResultStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditPackageCatalogOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    EditPackageCatalogOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for EditPackageCatalogOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IEditPackageCatalogOptions>();
}
unsafe impl windows_core::Interface for EditPackageCatalogOptions {
    type Vtable = <IEditPackageCatalogOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IEditPackageCatalogOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for EditPackageCatalogOptions {
    const NAME: &'static str = "Microsoft.Management.Deployment.EditPackageCatalogOptions";
}
unsafe impl Send for EditPackageCatalogOptions {}
unsafe impl Sync for EditPackageCatalogOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditPackageCatalogResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    EditPackageCatalogResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for EditPackageCatalogResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IEditPackageCatalogResult>();
}
unsafe impl windows_core::Interface for EditPackageCatalogResult {
    type Vtable = <IEditPackageCatalogResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IEditPackageCatalogResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for EditPackageCatalogResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.EditPackageCatalogResult";
}
unsafe impl Send for EditPackageCatalogResult {}
unsafe impl Sync for EditPackageCatalogResult {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FindPackagesOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    FindPackagesOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl FindPackagesOptions {
    pub fn new() -> windows_core::Result<Self> {
        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
    }
    fn IActivationFactory<
        R,
        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            FindPackagesOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn Selectors(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<PackageMatchFilter>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Selectors)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Filters(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<PackageMatchFilter>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Filters)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ResultLimit(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResultLimit)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetResultLimit(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetResultLimit)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for FindPackagesOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IFindPackagesOptions>();
}
unsafe impl windows_core::Interface for FindPackagesOptions {
    type Vtable = <IFindPackagesOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IFindPackagesOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for FindPackagesOptions {
    const NAME: &'static str = "Microsoft.Management.Deployment.FindPackagesOptions";
}
unsafe impl Send for FindPackagesOptions {}
unsafe impl Sync for FindPackagesOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FindPackagesResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    FindPackagesResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl FindPackagesResult {
    pub fn Status(&self) -> windows_core::Result<FindPackagesResultStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Matches(&self) -> windows_core::Result<windows_collections::IVectorView<MatchResult>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Matches)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn WasLimitExceeded(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WasLimitExceeded)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ExtendedErrorCode(&self) -> windows_core::Result<windows_core::HRESULT> {
        let this = &windows_core::Interface::cast::<IFindPackagesResult2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ExtendedErrorCode)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for FindPackagesResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IFindPackagesResult>();
}
unsafe impl windows_core::Interface for FindPackagesResult {
    type Vtable = <IFindPackagesResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IFindPackagesResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for FindPackagesResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.FindPackagesResult";
}
unsafe impl Send for FindPackagesResult {}
unsafe impl Sync for FindPackagesResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FindPackagesResultStatus(pub i32);
impl FindPackagesResultStatus {
    pub const Ok: Self = Self(0);
    pub const BlockedByPolicy: Self = Self(1);
    pub const CatalogError: Self = Self(2);
    pub const InternalError: Self = Self(3);
    pub const InvalidOptions: Self = Self(4);
    pub const AuthenticationError: Self = Self(5);
    pub const AccessDenied: Self = Self(6);
}
impl windows_core::imp::TypeKind for FindPackagesResultStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for FindPackagesResultStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.FindPackagesResultStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.FindPackagesResultStatus",
    );
}
windows_core::imp::define_winrt_interface!(
    IAddPackageCatalogOptions,
    IAddPackageCatalogOptions_Vtbl,
    0xc842f9da_e721_5cdc_938d_4ee84b1eaf68,
    b"Microsoft.Management.Deployment.IAddPackageCatalogOptions"
);
#[repr(C)]
pub struct IAddPackageCatalogOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IAddPackageCatalogResult,
    IAddPackageCatalogResult_Vtbl,
    0x0119c87a_cf30_5208_a204_2c5339d3063f,
    b"Microsoft.Management.Deployment.IAddPackageCatalogResult"
);
#[repr(C)]
pub struct IAddPackageCatalogResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IAuthenticationArguments,
    IAuthenticationArguments_Vtbl,
    0xe30ab203_7df5_5b44_9218_2ee866f241a0,
    b"Microsoft.Management.Deployment.IAuthenticationArguments"
);
#[repr(C)]
pub struct IAuthenticationArguments_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IAuthenticationInfo,
    IAuthenticationInfo_Vtbl,
    0x986a1a9d_84e6_56dc_b195_3b640dd4470a,
    b"Microsoft.Management.Deployment.IAuthenticationInfo"
);
#[repr(C)]
pub struct IAuthenticationInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICatalogPackage,
    ICatalogPackage_Vtbl,
    0x7aceab52_4735_53d5_8fd1_8cf7f64838dc,
    b"Microsoft.Management.Deployment.ICatalogPackage"
);
#[repr(C)]
pub struct ICatalogPackage_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub InstalledVersion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AvailableVersions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DefaultInstallVersion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetPackageVersionInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsUpdateAvailable:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICatalogPackage2,
    ICatalogPackage2_Vtbl,
    0x814e6641_24fd_5ae0_a2e1_e0c2dc407e1c,
    b"Microsoft.Management.Deployment.ICatalogPackage2"
);
#[repr(C)]
pub struct ICatalogPackage2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CheckInstalledStatusAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        InstalledStatusType,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CheckInstalledStatus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        InstalledStatusType,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CheckInstalledStatusAsync2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CheckInstalledStatus2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICatalogPackage3,
    ICatalogPackage3_Vtbl,
    0x80e88b39_088d_59a7_b168_0b5adff09c4d,
    b"Microsoft.Management.Deployment.ICatalogPackage3"
);
#[repr(C)]
pub struct ICatalogPackage3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CatalogPriority: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICatalogPackageMetadata,
    ICatalogPackageMetadata_Vtbl,
    0xffd4e24f_5add_5728_a9c0_d8803622a753,
    b"Microsoft.Management.Deployment.ICatalogPackageMetadata"
);
#[repr(C)]
pub struct ICatalogPackageMetadata_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICheckInstalledStatusResult,
    ICheckInstalledStatusResult_Vtbl,
    0x0d7f2e40_647a_5996_ac36_a0786751dd4f,
    b"Microsoft.Management.Deployment.ICheckInstalledStatusResult"
);
#[repr(C)]
pub struct ICheckInstalledStatusResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IConnectResult,
    IConnectResult_Vtbl,
    0x7e9bd693_9a94_5ec9_8eaf_70a8156b873d,
    b"Microsoft.Management.Deployment.IConnectResult"
);
#[repr(C)]
pub struct IConnectResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ConnectResultStatus,
    ) -> windows_core::HRESULT,
    pub PackageCatalog: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IConnectResult2,
    IConnectResult2_Vtbl,
    0xabaf2609_ee22_5bb0_b1e4_a390eec631fc,
    b"Microsoft.Management.Deployment.IConnectResult2"
);
#[repr(C)]
pub struct IConnectResult2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ExtendedErrorCode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICreateCompositePackageCatalogOptions,
    ICreateCompositePackageCatalogOptions_Vtbl,
    0x21abaa76_089d_51c5_a745_c85eefe70116,
    b"Microsoft.Management.Deployment.ICreateCompositePackageCatalogOptions"
);
#[repr(C)]
pub struct ICreateCompositePackageCatalogOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Catalogs: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CompositeSearchBehavior: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CompositeSearchBehavior,
    ) -> windows_core::HRESULT,
    pub SetCompositeSearchBehavior: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CompositeSearchBehavior,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICreateCompositePackageCatalogOptions2,
    ICreateCompositePackageCatalogOptions2_Vtbl,
    0x8c8fd1bd_8f72_5863_9495_ef2cd5bc823c,
    b"Microsoft.Management.Deployment.ICreateCompositePackageCatalogOptions2"
);
#[repr(C)]
pub struct ICreateCompositePackageCatalogOptions2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub InstalledScope: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageInstallScope,
    ) -> windows_core::HRESULT,
    pub SetInstalledScope: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PackageInstallScope,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDownloadOptions,
    IDownloadOptions_Vtbl,
    0x94c92c4b_43f5_5ca3_bbbe_9f432c9546bc,
    b"Microsoft.Management.Deployment.IDownloadOptions"
);
#[repr(C)]
pub struct IDownloadOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PackageVersionId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetPackageVersionId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub InstallerType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageInstallerType,
    ) -> windows_core::HRESULT,
    pub SetInstallerType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PackageInstallerType,
    ) -> windows_core::HRESULT,
    pub Scope: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageInstallScope,
    ) -> windows_core::HRESULT,
    pub SetScope: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PackageInstallScope,
    ) -> windows_core::HRESULT,
    pub Architecture: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ProcessorArchitecture,
    ) -> windows_core::HRESULT,
    pub SetArchitecture: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ProcessorArchitecture,
    ) -> windows_core::HRESULT,
    pub Locale: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetLocale: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DownloadDirectory: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetDownloadDirectory: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AllowHashMismatch:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAllowHashMismatch:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub SkipDependencies:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetSkipDependencies:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub AcceptPackageAgreements:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAcceptPackageAgreements:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub CorrelationData: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetCorrelationData: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDownloadOptions2,
    IDownloadOptions2_Vtbl,
    0x3d2bfa6c_892b_563f_8433_cd42c1d50d1c,
    b"Microsoft.Management.Deployment.IDownloadOptions2"
);
#[repr(C)]
pub struct IDownloadOptions2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AuthenticationArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetAuthenticationArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDownloadOptions3,
    IDownloadOptions3_Vtbl,
    0xafd0d76c_0c4b_5413_a362_797d95596017,
    b"Microsoft.Management.Deployment.IDownloadOptions3"
);
#[repr(C)]
pub struct IDownloadOptions3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SkipMicrosoftStoreLicense:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetSkipMicrosoftStoreLicense:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub Platform: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut WindowsPlatform,
    ) -> windows_core::HRESULT,
    pub SetPlatform:
        unsafe extern "system" fn(*mut core::ffi::c_void, WindowsPlatform) -> windows_core::HRESULT,
    pub TargetOSVersion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetTargetOSVersion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDownloadResult,
    IDownloadResult_Vtbl,
    0x024ec7bb_da1a_5d15_b4d6_a33253269260,
    b"Microsoft.Management.Deployment.IDownloadResult"
);
#[repr(C)]
pub struct IDownloadResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CorrelationData: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DownloadResultStatus,
    ) -> windows_core::HRESULT,
    pub ExtendedErrorCode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IEditPackageCatalogOptions,
    IEditPackageCatalogOptions_Vtbl,
    0x81f2b672_266b_53c5_aa49_80eebbde344b,
    b"Microsoft.Management.Deployment.IEditPackageCatalogOptions"
);
#[repr(C)]
pub struct IEditPackageCatalogOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IEditPackageCatalogResult,
    IEditPackageCatalogResult_Vtbl,
    0xbc279bbb_92d2_5e34_96fe_d377396ad12a,
    b"Microsoft.Management.Deployment.IEditPackageCatalogResult"
);
#[repr(C)]
pub struct IEditPackageCatalogResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IFindPackagesOptions,
    IFindPackagesOptions_Vtbl,
    0xa5270edd_7da7_57a3_bace_f2593553561f,
    b"Microsoft.Management.Deployment.IFindPackagesOptions"
);
#[repr(C)]
pub struct IFindPackagesOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Selectors: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Filters: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ResultLimit:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetResultLimit:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFindPackagesResult,
    IFindPackagesResult_Vtbl,
    0x8760dc7a_a46b_5511_9986_826f8b0a0941,
    b"Microsoft.Management.Deployment.IFindPackagesResult"
);
#[repr(C)]
pub struct IFindPackagesResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut FindPackagesResultStatus,
    ) -> windows_core::HRESULT,
    pub Matches: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub WasLimitExceeded:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFindPackagesResult2,
    IFindPackagesResult2_Vtbl,
    0xfc45b470_7290_5a4b_925f_52b1d73fc58b,
    b"Microsoft.Management.Deployment.IFindPackagesResult2"
);
#[repr(C)]
pub struct IFindPackagesResult2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ExtendedErrorCode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInstallOptions,
    IInstallOptions_Vtbl,
    0x6ee9db69_ab48_5e72_a474_33a924cd23b3,
    b"Microsoft.Management.Deployment.IInstallOptions"
);
#[repr(C)]
pub struct IInstallOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PackageVersionId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetPackageVersionId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PreferredInstallLocation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetPreferredInstallLocation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PackageInstallScope: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageInstallScope,
    ) -> windows_core::HRESULT,
    pub SetPackageInstallScope: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PackageInstallScope,
    ) -> windows_core::HRESULT,
    pub PackageInstallMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageInstallMode,
    ) -> windows_core::HRESULT,
    pub SetPackageInstallMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PackageInstallMode,
    ) -> windows_core::HRESULT,
    pub LogOutputPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetLogOutputPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AllowHashMismatch:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAllowHashMismatch:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub ReplacementInstallerArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetReplacementInstallerArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CorrelationData: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetCorrelationData: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AdditionalPackageCatalogArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetAdditionalPackageCatalogArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInstallOptions2,
    IInstallOptions2_Vtbl,
    0x8ebba822_fea1_583c_9d3d_a5d88750ce62,
    b"Microsoft.Management.Deployment.IInstallOptions2"
);
#[repr(C)]
pub struct IInstallOptions2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AllowedArchitectures: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInstallOptions3,
    IInstallOptions3_Vtbl,
    0x95c289ad_5c59_52cc_aa06_383274c98440,
    b"Microsoft.Management.Deployment.IInstallOptions3"
);
#[repr(C)]
pub struct IInstallOptions3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AllowUpgradeToUnknownVersion:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAllowUpgradeToUnknownVersion:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInstallOptions4,
    IInstallOptions4_Vtbl,
    0x50e8d7ad_c7c6_5e78_a794_83f5ef04f1b9,
    b"Microsoft.Management.Deployment.IInstallOptions4"
);
#[repr(C)]
pub struct IInstallOptions4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Force:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetForce: unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInstallOptions5,
    IInstallOptions5_Vtbl,
    0xcda16279_1ebe_58e4_b976_6cc94d891dd9,
    b"Microsoft.Management.Deployment.IInstallOptions5"
);
#[repr(C)]
pub struct IInstallOptions5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AdditionalInstallerArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetAdditionalInstallerArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AcceptPackageAgreements:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAcceptPackageAgreements:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub BypassIsStoreClientBlockedPolicyCheck:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetBypassIsStoreClientBlockedPolicyCheck:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInstallOptions6,
    IInstallOptions6_Vtbl,
    0x0ccf6bed_ebc5_5504_97f5_7a757398fbfe,
    b"Microsoft.Management.Deployment.IInstallOptions6"
);
#[repr(C)]
pub struct IInstallOptions6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SkipDependencies:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetSkipDependencies:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub InstallerType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageInstallerType,
    ) -> windows_core::HRESULT,
    pub SetInstallerType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PackageInstallerType,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInstallOptions7,
    IInstallOptions7_Vtbl,
    0xde8e9f42_99b0_5676_ac28_df475f77ddb2,
    b"Microsoft.Management.Deployment.IInstallOptions7"
);
#[repr(C)]
pub struct IInstallOptions7_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AuthenticationArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetAuthenticationArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInstallOptions8,
    IInstallOptions8_Vtbl,
    0x573277ca_e020_5be6_8ae4_f9a9ca356971,
    b"Microsoft.Management.Deployment.IInstallOptions8"
);
#[repr(C)]
pub struct IInstallOptions8_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub InstallDependenciesOnly:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetInstallDependenciesOnly:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInstallResult,
    IInstallResult_Vtbl,
    0x0d00ed2d_448b_58c4_8e12_5bb808845fa5,
    b"Microsoft.Management.Deployment.IInstallResult"
);
#[repr(C)]
pub struct IInstallResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CorrelationData: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RebootRequired:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut InstallResultStatus,
    ) -> windows_core::HRESULT,
    pub ExtendedErrorCode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInstallResult2,
    IInstallResult2_Vtbl,
    0xa3e71b86_d480_5079_981a_60733e445adf,
    b"Microsoft.Management.Deployment.IInstallResult2"
);
#[repr(C)]
pub struct IInstallResult2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub InstallerErrorCode:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IMatchResult,
    IMatchResult_Vtbl,
    0x5500b7ae_25eb_5cd4_8fbb_9d1cb23b5696,
    b"Microsoft.Management.Deployment.IMatchResult"
);
#[repr(C)]
pub struct IMatchResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CatalogPackage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub MatchCriteria: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalog,
    IPackageCatalog_Vtbl,
    0x036a0492_9532_54e2_84a0_b4418e4403b4,
    b"Microsoft.Management.Deployment.IPackageCatalog"
);
#[repr(C)]
pub struct IPackageCatalog_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsComposite:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub Info: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FindPackagesAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FindPackages: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalogConnectionValidationEventArgs,
    IPackageCatalogConnectionValidationEventArgs_Vtbl,
    0x2e1bdf2a_86a5_5f26_b7a1_a08a92ae1a97,
    b"Microsoft.Management.Deployment.IPackageCatalogConnectionValidationEventArgs"
);
#[repr(C)]
pub struct IPackageCatalogConnectionValidationEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalogInfo,
    IPackageCatalogInfo_Vtbl,
    0xfaaaa46d_78f2_5567_b228_a7a6385eaed8,
    b"Microsoft.Management.Deployment.IPackageCatalogInfo"
);
#[repr(C)]
pub struct IPackageCatalogInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Type: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Argument: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub LastUpdateTime: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_time::DateTime,
    ) -> windows_core::HRESULT,
    pub Origin: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageCatalogOrigin,
    ) -> windows_core::HRESULT,
    pub TrustLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageCatalogTrustLevel,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalogInfo2,
    IPackageCatalogInfo2_Vtbl,
    0xae6fb7db_40fd_52ec_bd01_86a06681afc3,
    b"Microsoft.Management.Deployment.IPackageCatalogInfo2"
);
#[repr(C)]
pub struct IPackageCatalogInfo2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Explicit:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalogInfo3,
    IPackageCatalogInfo3_Vtbl,
    0x5a7fc7f4_c149_52ae_a7fc_e60b7bdde24f,
    b"Microsoft.Management.Deployment.IPackageCatalogInfo3"
);
#[repr(C)]
pub struct IPackageCatalogInfo3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Priority:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalogReference,
    IPackageCatalogReference_Vtbl,
    0x84354608_3c95_55f0_8836_78ada3d2c203,
    b"Microsoft.Management.Deployment.IPackageCatalogReference"
);
#[repr(C)]
pub struct IPackageCatalogReference_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsComposite:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub Info: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ConnectAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Connect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalogReference2,
    IPackageCatalogReference2_Vtbl,
    0x1d1d76ef_3b7d_5383_ba5e_cdb0203c5e1c,
    b"Microsoft.Management.Deployment.IPackageCatalogReference2"
);
#[repr(C)]
pub struct IPackageCatalogReference2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AdditionalPackageCatalogArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetAdditionalPackageCatalogArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalogReference3,
    IPackageCatalogReference3_Vtbl,
    0x10fd6007_da3d_529c_a917_9138aae34c2e,
    b"Microsoft.Management.Deployment.IPackageCatalogReference3"
);
#[repr(C)]
pub struct IPackageCatalogReference3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SourceAgreements: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AcceptSourceAgreements:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAcceptSourceAgreements:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalogReference4,
    IPackageCatalogReference4_Vtbl,
    0x12c6b72d_f7f6_501e_9cd2_dcd8b641a3aa,
    b"Microsoft.Management.Deployment.IPackageCatalogReference4"
);
#[repr(C)]
pub struct IPackageCatalogReference4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PackageCatalogBackgroundUpdateInterval: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_time::TimeSpan,
    )
        -> windows_core::HRESULT,
    pub SetPackageCatalogBackgroundUpdateInterval:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            windows_time::TimeSpan,
        ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalogReference5,
    IPackageCatalogReference5_Vtbl,
    0x4c8df888_7a5d_5e03_8431_42a667bb6a7e,
    b"Microsoft.Management.Deployment.IPackageCatalogReference5"
);
#[repr(C)]
pub struct IPackageCatalogReference5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub InstalledPackageInformationOnly:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetInstalledPackageInformationOnly:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalogReference6,
    IPackageCatalogReference6_Vtbl,
    0x2f0d3a5f_4537_5a31_b2dd_8b5d1785390b,
    b"Microsoft.Management.Deployment.IPackageCatalogReference6"
);
#[repr(C)]
pub struct IPackageCatalogReference6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AuthenticationArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetAuthenticationArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AuthenticationInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalogReference7,
    IPackageCatalogReference7_Vtbl,
    0x14675454_4a43_5c61_aa17_89b55148a9df,
    b"Microsoft.Management.Deployment.IPackageCatalogReference7"
);
#[repr(C)]
pub struct IPackageCatalogReference7_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub RefreshPackageCatalogAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalogReference8,
    IPackageCatalogReference8_Vtbl,
    0x26be71ca_a8cc_534f_8e1a_1cbe452cd243,
    b"Microsoft.Management.Deployment.IPackageCatalogReference8"
);
#[repr(C)]
pub struct IPackageCatalogReference8_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ConnectionValidationHandler: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetConnectionValidationHandler: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsConnectionValidationHandlerEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageInstallerInfo,
    IPackageInstallerInfo_Vtbl,
    0x8dadb434_9875_5815_9c17_8223f70147ad,
    b"Microsoft.Management.Deployment.IPackageInstallerInfo"
);
#[repr(C)]
pub struct IPackageInstallerInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IPackageManager,
    IPackageManager_Vtbl,
    0xb375e3b9_f2e0_5c93_87a7_b67497f7e593,
    b"Microsoft.Management.Deployment.IPackageManager"
);
#[repr(C)]
pub struct IPackageManager_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetPackageCatalogs: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetPredefinedPackageCatalog: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PredefinedPackageCatalog,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetLocalPackageCatalog: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        LocalPackageCatalog,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetPackageCatalogByName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateCompositePackageCatalog: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub InstallPackageAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageManager2,
    IPackageManager2_Vtbl,
    0x97836b07_3c72_507e_a46d_2f9a56e1ab0a,
    b"Microsoft.Management.Deployment.IPackageManager2"
);
#[repr(C)]
pub struct IPackageManager2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetInstallProgress: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageManager3,
    IPackageManager3_Vtbl,
    0x0e93b929_7276_5932_9b3d_b401a4210d97,
    b"Microsoft.Management.Deployment.IPackageManager3"
);
#[repr(C)]
pub struct IPackageManager3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub UpgradePackageAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub UninstallPackageAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetUninstallProgress: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageManager4,
    IPackageManager4_Vtbl,
    0xb5d66836_40ab_510d_b93a_ee81a5a2e2b6,
    b"Microsoft.Management.Deployment.IPackageManager4"
);
#[repr(C)]
pub struct IPackageManager4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DownloadPackageAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetDownloadProgress: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageManager5,
    IPackageManager5_Vtbl,
    0x4cc8a261_a65e_5751_8892_cd9bccec50ba,
    b"Microsoft.Management.Deployment.IPackageManager5"
);
#[repr(C)]
pub struct IPackageManager5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub RepairPackageAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageManager6,
    IPackageManager6_Vtbl,
    0xa8ca6a84_733c_5c5f_95cc_f54ac8a9c267,
    b"Microsoft.Management.Deployment.IPackageManager6"
);
#[repr(C)]
pub struct IPackageManager6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AddPackageCatalogAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemovePackageCatalogAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageManager7,
    IPackageManager7_Vtbl,
    0x90eefb2d_222a_550a_8b52_31095ef7ce0a,
    b"Microsoft.Management.Deployment.IPackageManager7"
);
#[repr(C)]
pub struct IPackageManager7_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Version: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageManager8,
    IPackageManager8_Vtbl,
    0xf9585ecc_2647_59ad_b2d9_5a3ba0c57597,
    b"Microsoft.Management.Deployment.IPackageManager8"
);
#[repr(C)]
pub struct IPackageManager8_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub EditPackageCatalog: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageMatchFilter,
    IPackageMatchFilter_Vtbl,
    0xd981eca3_4de5_5ad7_967a_698c7d60fc3b,
    b"Microsoft.Management.Deployment.IPackageMatchFilter"
);
#[repr(C)]
pub struct IPackageMatchFilter_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Option: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageFieldMatchOption,
    ) -> windows_core::HRESULT,
    pub SetOption: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PackageFieldMatchOption,
    ) -> windows_core::HRESULT,
    pub Field: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageMatchField,
    ) -> windows_core::HRESULT,
    pub SetField: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PackageMatchField,
    ) -> windows_core::HRESULT,
    pub Value: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetValue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageVersionId,
    IPackageVersionId_Vtbl,
    0x75a4b385_ee41_5607_a6c3_eb4dcb348093,
    b"Microsoft.Management.Deployment.IPackageVersionId"
);
#[repr(C)]
pub struct IPackageVersionId_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PackageCatalogId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Version: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Channel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageVersionInfo,
    IPackageVersionInfo_Vtbl,
    0x13202ae0_8f11_58dd_a91c_917df75c6dc0,
    b"Microsoft.Management.Deployment.IPackageVersionInfo"
);
#[repr(C)]
pub struct IPackageVersionInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetMetadata: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PackageVersionMetadataField,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DisplayName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Version: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Channel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PackageFamilyNames: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ProductCodes: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PackageCatalog: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageVersionInfo2,
    IPackageVersionInfo2_Vtbl,
    0x69be5693_63b7_52d5_a66d_c3fc132c1c9b,
    b"Microsoft.Management.Deployment.IPackageVersionInfo2"
);
#[repr(C)]
pub struct IPackageVersionInfo2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CompareToVersion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut CompareResult,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageVersionInfo3,
    IPackageVersionInfo3_Vtbl,
    0x9eeb5f0f_0c2d_5f4f_b097_e4e8ac4033f9,
    b"Microsoft.Management.Deployment.IPackageVersionInfo3"
);
#[repr(C)]
pub struct IPackageVersionInfo3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub HasApplicableInstaller: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub Publisher: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageVersionInfo4,
    IPackageVersionInfo4_Vtbl,
    0x80a48d20_594b_576a_b40e_4188ea373198,
    b"Microsoft.Management.Deployment.IPackageVersionInfo4"
);
#[repr(C)]
pub struct IPackageVersionInfo4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetCatalogPackageMetadata: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetCatalogPackageMetadata2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetApplicableInstaller: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IRefreshPackageCatalogResult,
    IRefreshPackageCatalogResult_Vtbl,
    0x525e4e5e_4bf0_58c4_ae48_f7c5803bcc9b,
    b"Microsoft.Management.Deployment.IRefreshPackageCatalogResult"
);
#[repr(C)]
pub struct IRefreshPackageCatalogResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IRemovePackageCatalogOptions,
    IRemovePackageCatalogOptions_Vtbl,
    0xd2e0f22a_a5e5_5ea7_9a3b_ef74469bb6d1,
    b"Microsoft.Management.Deployment.IRemovePackageCatalogOptions"
);
#[repr(C)]
pub struct IRemovePackageCatalogOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IRemovePackageCatalogResult,
    IRemovePackageCatalogResult_Vtbl,
    0x89f57e97_b99d_5420_a9f5_a3a002668b3b,
    b"Microsoft.Management.Deployment.IRemovePackageCatalogResult"
);
#[repr(C)]
pub struct IRemovePackageCatalogResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IRepairOptions,
    IRepairOptions_Vtbl,
    0x263f0546_2d7e_53a0_b8d1_75b74817ff18,
    b"Microsoft.Management.Deployment.IRepairOptions"
);
#[repr(C)]
pub struct IRepairOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IRepairResult,
    IRepairResult_Vtbl,
    0x35feac12_9b49_5217_9fbd_31f159e5049e,
    b"Microsoft.Management.Deployment.IRepairResult"
);
#[repr(C)]
pub struct IRepairResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ISourceAgreement,
    ISourceAgreement_Vtbl,
    0xae4fc30f_01eb_519e_afe6_e60947022e9d,
    b"Microsoft.Management.Deployment.ISourceAgreement"
);
#[repr(C)]
pub struct ISourceAgreement_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IUninstallOptions,
    IUninstallOptions_Vtbl,
    0x3ebc67f0_8339_594b_8a42_f90b69d02bbe,
    b"Microsoft.Management.Deployment.IUninstallOptions"
);
#[repr(C)]
pub struct IUninstallOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IUninstallResult,
    IUninstallResult_Vtbl,
    0xfc22eb55_e8ba_5819_9ffa_b0c0f8425cc1,
    b"Microsoft.Management.Deployment.IUninstallResult"
);
#[repr(C)]
pub struct IUninstallResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstallOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InstallOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl InstallOptions {
    pub fn new() -> windows_core::Result<Self> {
        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
    }
    fn IActivationFactory<
        R,
        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InstallOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn PackageVersionId(&self) -> windows_core::Result<PackageVersionId> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageVersionId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetPackageVersionId<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<PackageVersionId>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetPackageVersionId)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn PreferredInstallLocation(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PreferredInstallLocation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetPreferredInstallLocation(
        &self,
        value: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPreferredInstallLocation)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn PackageInstallScope(&self) -> windows_core::Result<PackageInstallScope> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageInstallScope)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPackageInstallScope(&self, value: PackageInstallScope) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPackageInstallScope)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PackageInstallMode(&self) -> windows_core::Result<PackageInstallMode> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageInstallMode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPackageInstallMode(&self, value: PackageInstallMode) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPackageInstallMode)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn LogOutputPath(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LogOutputPath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetLogOutputPath(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetLogOutputPath)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn AllowHashMismatch(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowHashMismatch)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAllowHashMismatch(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAllowHashMismatch)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ReplacementInstallerArguments(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ReplacementInstallerArguments)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetReplacementInstallerArguments(
        &self,
        value: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetReplacementInstallerArguments)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn CorrelationData(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CorrelationData)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetCorrelationData(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCorrelationData)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn AdditionalPackageCatalogArguments(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AdditionalPackageCatalogArguments)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetAdditionalPackageCatalogArguments(
        &self,
        value: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAdditionalPackageCatalogArguments)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn AllowedArchitectures(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<ProcessorArchitecture>> {
        let this = &windows_core::Interface::cast::<IInstallOptions2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AllowedArchitectures)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn AllowUpgradeToUnknownVersion(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IInstallOptions3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AllowUpgradeToUnknownVersion)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAllowUpgradeToUnknownVersion(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IInstallOptions3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAllowUpgradeToUnknownVersion)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn Force(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IInstallOptions4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Force)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetForce(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IInstallOptions4>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetForce)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn AdditionalInstallerArguments(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IInstallOptions5>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AdditionalInstallerArguments)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetAdditionalInstallerArguments(
        &self,
        value: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IInstallOptions5>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAdditionalInstallerArguments)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn AcceptPackageAgreements(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IInstallOptions5>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AcceptPackageAgreements)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAcceptPackageAgreements(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IInstallOptions5>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAcceptPackageAgreements)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn BypassIsStoreClientBlockedPolicyCheck(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IInstallOptions5>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).BypassIsStoreClientBlockedPolicyCheck)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetBypassIsStoreClientBlockedPolicyCheck(
        &self,
        value: bool,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IInstallOptions5>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetBypassIsStoreClientBlockedPolicyCheck)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn SkipDependencies(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IInstallOptions6>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SkipDependencies)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetSkipDependencies(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IInstallOptions6>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetSkipDependencies)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn InstallerType(&self) -> windows_core::Result<PackageInstallerType> {
        let this = &windows_core::Interface::cast::<IInstallOptions6>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).InstallerType)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInstallerType(&self, value: PackageInstallerType) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IInstallOptions6>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetInstallerType)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn AuthenticationArguments(&self) -> windows_core::Result<AuthenticationArguments> {
        let this = &windows_core::Interface::cast::<IInstallOptions7>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AuthenticationArguments)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetAuthenticationArguments<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<AuthenticationArguments>,
    {
        let this = &windows_core::Interface::cast::<IInstallOptions7>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAuthenticationArguments)(
                windows_core::Interface::as_raw(this),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn InstallDependenciesOnly(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IInstallOptions8>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).InstallDependenciesOnly)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInstallDependenciesOnly(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IInstallOptions8>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetInstallDependenciesOnly)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for InstallOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInstallOptions>();
}
unsafe impl windows_core::Interface for InstallOptions {
    type Vtable = <IInstallOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInstallOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InstallOptions {
    const NAME: &'static str = "Microsoft.Management.Deployment.InstallOptions";
}
unsafe impl Send for InstallOptions {}
unsafe impl Sync for InstallOptions {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InstallProgress {
    pub State: PackageInstallProgressState,
    pub BytesDownloaded: u64,
    pub BytesRequired: u64,
    pub DownloadProgress: f64,
    pub InstallationProgress: f64,
}
impl windows_core::imp::TypeKind for InstallProgress {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for InstallProgress {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Microsoft.Management.Deployment.InstallProgress;enum(Microsoft.Management.Deployment.PackageInstallProgressState;i4);u8;u8;f8;f8)") ;
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.InstallProgress",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstallResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InstallResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl InstallResult {
    pub fn CorrelationData(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CorrelationData)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn RebootRequired(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RebootRequired)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Status(&self) -> windows_core::Result<InstallResultStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ExtendedErrorCode(&self) -> windows_core::Result<windows_core::HRESULT> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExtendedErrorCode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn InstallerErrorCode(&self) -> windows_core::Result<u32> {
        let this = &windows_core::Interface::cast::<IInstallResult2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).InstallerErrorCode)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for InstallResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInstallResult>();
}
unsafe impl windows_core::Interface for InstallResult {
    type Vtable = <IInstallResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInstallResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InstallResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.InstallResult";
}
unsafe impl Send for InstallResult {}
unsafe impl Sync for InstallResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct InstallResultStatus(pub i32);
impl InstallResultStatus {
    pub const Ok: Self = Self(0);
    pub const BlockedByPolicy: Self = Self(1);
    pub const CatalogError: Self = Self(2);
    pub const InternalError: Self = Self(3);
    pub const InvalidOptions: Self = Self(4);
    pub const DownloadError: Self = Self(5);
    pub const InstallError: Self = Self(6);
    pub const ManifestError: Self = Self(7);
    pub const NoApplicableInstallers: Self = Self(8);
    pub const NoApplicableUpgrade: Self = Self(9);
    pub const PackageAgreementsNotAccepted: Self = Self(10);
}
impl windows_core::imp::TypeKind for InstallResultStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for InstallResultStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.InstallResultStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.InstallResultStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct InstalledStatusType(pub u32);
impl InstalledStatusType {
    pub const None: Self = Self(0);
    pub const AppsAndFeaturesEntry: Self = Self(1);
    pub const AppsAndFeaturesEntryInstallLocation: Self = Self(2);
    pub const AppsAndFeaturesEntryInstallLocationFile: Self = Self(4);
    pub const DefaultInstallLocation: Self = Self(8);
    pub const DefaultInstallLocationFile: Self = Self(16);
    pub const AllAppsAndFeaturesEntryChecks: Self = Self(7);
    pub const AllDefaultInstallLocationChecks: Self = Self(24);
    pub const AllChecks: Self = Self(31);
}
impl windows_core::imp::TypeKind for InstalledStatusType {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for InstalledStatusType {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.InstalledStatusType;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.InstalledStatusType",
    );
}
impl InstalledStatusType {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for InstalledStatusType {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for InstalledStatusType {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for InstalledStatusType {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for InstalledStatusType {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for InstalledStatusType {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LocalPackageCatalog(pub i32);
impl LocalPackageCatalog {
    pub const InstalledPackages: Self = Self(0);
    pub const InstallingPackages: Self = Self(1);
}
impl windows_core::imp::TypeKind for LocalPackageCatalog {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for LocalPackageCatalog {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.LocalPackageCatalog;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.LocalPackageCatalog",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    MatchResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl MatchResult {
    pub fn CatalogPackage(&self) -> windows_core::Result<CatalogPackage> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CatalogPackage)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn MatchCriteria(&self) -> windows_core::Result<PackageMatchFilter> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MatchCriteria)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for MatchResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IMatchResult>();
}
unsafe impl windows_core::Interface for MatchResult {
    type Vtable = <IMatchResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IMatchResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for MatchResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.MatchResult";
}
unsafe impl Send for MatchResult {}
unsafe impl Sync for MatchResult {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageCatalog(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageCatalog,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageCatalog {
    pub fn IsComposite(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsComposite)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Info(&self) -> windows_core::Result<PackageCatalogInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Info)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn FindPackagesAsync<P0>(
        &self,
        options: P0,
    ) -> windows_core::Result<windows_future::IAsyncOperation<FindPackagesResult>>
    where
        P0: windows_core::Param<FindPackagesOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FindPackagesAsync)(
                windows_core::Interface::as_raw(self),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn FindPackages<P0>(&self, options: P0) -> windows_core::Result<FindPackagesResult>
    where
        P0: windows_core::Param<FindPackagesOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FindPackages)(
                windows_core::Interface::as_raw(self),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for PackageCatalog {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageCatalog>();
}
unsafe impl windows_core::Interface for PackageCatalog {
    type Vtable = <IPackageCatalog as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageCatalog as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageCatalog {
    const NAME: &'static str = "Microsoft.Management.Deployment.PackageCatalog";
}
unsafe impl Send for PackageCatalog {}
unsafe impl Sync for PackageCatalog {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageCatalogConnectionValidationEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageCatalogConnectionValidationEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for PackageCatalogConnectionValidationEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        IPackageCatalogConnectionValidationEventArgs,
    >();
}
unsafe impl windows_core::Interface for PackageCatalogConnectionValidationEventArgs {
    type Vtable = <IPackageCatalogConnectionValidationEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IPackageCatalogConnectionValidationEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageCatalogConnectionValidationEventArgs {
    const NAME: &'static str =
        "Microsoft.Management.Deployment.PackageCatalogConnectionValidationEventArgs";
}
unsafe impl Send for PackageCatalogConnectionValidationEventArgs {}
unsafe impl Sync for PackageCatalogConnectionValidationEventArgs {}
windows_core::imp::define_interface!(
    PackageCatalogConnectionValidationHandler,
    PackageCatalogConnectionValidationHandler_Vtbl,
    0x1c492bda_41eb_50e1_b00e_e536df58ae9e
);
impl windows_core::RuntimeType for PackageCatalogConnectionValidationHandler {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_interface::<Self>();
}
impl PackageCatalogConnectionValidationHandler {
    pub fn new<
        F: Fn(
                windows_core::Ref<PackageCatalogConnectionValidationEventArgs>,
            ) -> windows_core::Result<PackageCatalogConnectionValidationResult>
            + Send
            + Sync
            + 'static,
    >(
        invoke: F,
    ) -> Self {
        let com = windows_core::imp::DelegateBox::<Self, F>::new(
            &PackageCatalogConnectionValidationHandlerBox::<F>::VTABLE,
            invoke,
        );
        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
    }
    pub fn Invoke<P0>(
        &self,
        args: P0,
    ) -> windows_core::Result<PackageCatalogConnectionValidationResult>
    where
        P0: windows_core::Param<PackageCatalogConnectionValidationEventArgs>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Invoke)(
                windows_core::Interface::as_raw(self),
                args.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct PackageCatalogConnectionValidationHandler_Vtbl {
    base__: windows_core::IUnknown_Vtbl,
    Invoke: unsafe extern "system" fn(
        this: *mut core::ffi::c_void,
        args: *mut core::ffi::c_void,
        result__: *mut PackageCatalogConnectionValidationResult,
    ) -> windows_core::HRESULT,
}
struct PackageCatalogConnectionValidationHandlerBox<
    F: Fn(
            windows_core::Ref<PackageCatalogConnectionValidationEventArgs>,
        ) -> windows_core::Result<PackageCatalogConnectionValidationResult>
        + Send
        + Sync
        + 'static,
>(core::marker::PhantomData<(fn() -> F,)>);
impl<
    F: Fn(
            windows_core::Ref<PackageCatalogConnectionValidationEventArgs>,
        ) -> windows_core::Result<PackageCatalogConnectionValidationResult>
        + Send
        + Sync
        + 'static,
> PackageCatalogConnectionValidationHandlerBox<F>
{
    const VTABLE: PackageCatalogConnectionValidationHandler_Vtbl =
        PackageCatalogConnectionValidationHandler_Vtbl {
            base__: windows_core::IUnknown_Vtbl {
                QueryInterface: windows_core::imp::DelegateBox::<
                    PackageCatalogConnectionValidationHandler,
                    F,
                >::QueryInterface,
                AddRef: windows_core::imp::DelegateBox::<
                    PackageCatalogConnectionValidationHandler,
                    F,
                >::AddRef,
                Release: windows_core::imp::DelegateBox::<
                    PackageCatalogConnectionValidationHandler,
                    F,
                >::Release,
            },
            Invoke: Self::Invoke,
        };
    unsafe extern "system" fn Invoke(
        this: *mut core::ffi::c_void,
        args: *mut core::ffi::c_void,
        result__: *mut PackageCatalogConnectionValidationResult,
    ) -> windows_core::HRESULT {
        unsafe {
            let this = &*(this as *mut *mut core::ffi::c_void
                as *mut windows_core::imp::DelegateBox<
                    PackageCatalogConnectionValidationHandler,
                    F,
                >);
            match (this.invoke)(core::mem::transmute_copy(&args)) {
                Ok(ok__) => {
                    result__.write(ok__);
                    windows_core::HRESULT(0)
                }
                Err(err) => {
                    result__.write_bytes(0, 1);
                    err.into()
                }
            }
        }
    }
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageCatalogConnectionValidationResult(pub i32);
impl PackageCatalogConnectionValidationResult {
    pub const Ok: Self = Self(0);
    pub const CertificateRejected: Self = Self(1);
}
impl windows_core::imp::TypeKind for PackageCatalogConnectionValidationResult {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageCatalogConnectionValidationResult {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PackageCatalogConnectionValidationResult;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PackageCatalogConnectionValidationResult",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageCatalogInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageCatalogInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageCatalogInfo {
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Name(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Name)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Type(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Type)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Argument(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Argument)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn LastUpdateTime(&self) -> windows_core::Result<windows_time::DateTime> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LastUpdateTime)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Origin(&self) -> windows_core::Result<PackageCatalogOrigin> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Origin)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn TrustLevel(&self) -> windows_core::Result<PackageCatalogTrustLevel> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TrustLevel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Explicit(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IPackageCatalogInfo2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Explicit)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Priority(&self) -> windows_core::Result<i32> {
        let this = &windows_core::Interface::cast::<IPackageCatalogInfo3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Priority)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for PackageCatalogInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageCatalogInfo>();
}
unsafe impl windows_core::Interface for PackageCatalogInfo {
    type Vtable = <IPackageCatalogInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageCatalogInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageCatalogInfo {
    const NAME: &'static str = "Microsoft.Management.Deployment.PackageCatalogInfo";
}
unsafe impl Send for PackageCatalogInfo {}
unsafe impl Sync for PackageCatalogInfo {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageCatalogOrigin(pub i32);
impl PackageCatalogOrigin {
    pub const Predefined: Self = Self(0);
    pub const User: Self = Self(1);
}
impl windows_core::imp::TypeKind for PackageCatalogOrigin {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageCatalogOrigin {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PackageCatalogOrigin;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PackageCatalogOrigin",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageCatalogReference(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageCatalogReference,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageCatalogReference {
    pub fn IsComposite(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsComposite)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Info(&self) -> windows_core::Result<PackageCatalogInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Info)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ConnectAsync(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncOperation<ConnectResult>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ConnectAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Connect(&self) -> windows_core::Result<ConnectResult> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Connect)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn AdditionalPackageCatalogArguments(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AdditionalPackageCatalogArguments)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetAdditionalPackageCatalogArguments(
        &self,
        value: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAdditionalPackageCatalogArguments)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn SourceAgreements(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<SourceAgreement>> {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SourceAgreements)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn AcceptSourceAgreements(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AcceptSourceAgreements)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAcceptSourceAgreements(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAcceptSourceAgreements)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn PackageCatalogBackgroundUpdateInterval(
        &self,
    ) -> windows_core::Result<windows_time::TimeSpan> {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PackageCatalogBackgroundUpdateInterval)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPackageCatalogBackgroundUpdateInterval(
        &self,
        value: windows_time::TimeSpan,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference4>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetPackageCatalogBackgroundUpdateInterval)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn InstalledPackageInformationOnly(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference5>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).InstalledPackageInformationOnly)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInstalledPackageInformationOnly(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference5>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetInstalledPackageInformationOnly)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn AuthenticationArguments(&self) -> windows_core::Result<AuthenticationArguments> {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference6>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AuthenticationArguments)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetAuthenticationArguments<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<AuthenticationArguments>,
    {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference6>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAuthenticationArguments)(
                windows_core::Interface::as_raw(this),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn AuthenticationInfo(&self) -> windows_core::Result<AuthenticationInfo> {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference6>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AuthenticationInfo)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RefreshPackageCatalogAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<RefreshPackageCatalogResult, f64>,
    > {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference7>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RefreshPackageCatalogAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ConnectionValidationHandler(
        &self,
    ) -> windows_core::Result<PackageCatalogConnectionValidationHandler> {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference8>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ConnectionValidationHandler)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetConnectionValidationHandler<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<PackageCatalogConnectionValidationHandler>,
    {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference8>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetConnectionValidationHandler)(
                windows_core::Interface::as_raw(this),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn IsConnectionValidationHandlerEnabled(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IPackageCatalogReference8>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsConnectionValidationHandlerEnabled)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for PackageCatalogReference {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageCatalogReference>();
}
unsafe impl windows_core::Interface for PackageCatalogReference {
    type Vtable = <IPackageCatalogReference as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageCatalogReference as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageCatalogReference {
    const NAME: &'static str = "Microsoft.Management.Deployment.PackageCatalogReference";
}
unsafe impl Send for PackageCatalogReference {}
unsafe impl Sync for PackageCatalogReference {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageCatalogTrustLevel(pub i32);
impl PackageCatalogTrustLevel {
    pub const None: Self = Self(0);
    pub const Trusted: Self = Self(1);
}
impl windows_core::imp::TypeKind for PackageCatalogTrustLevel {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageCatalogTrustLevel {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PackageCatalogTrustLevel;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PackageCatalogTrustLevel",
    );
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PackageDownloadProgress {
    pub State: PackageDownloadProgressState,
    pub BytesDownloaded: u64,
    pub BytesRequired: u64,
    pub DownloadProgress: f64,
}
impl windows_core::imp::TypeKind for PackageDownloadProgress {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageDownloadProgress {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Microsoft.Management.Deployment.PackageDownloadProgress;enum(Microsoft.Management.Deployment.PackageDownloadProgressState;i4);u8;u8;f8)") ;
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PackageDownloadProgress",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageDownloadProgressState(pub i32);
impl PackageDownloadProgressState {
    pub const Queued: Self = Self(0);
    pub const Downloading: Self = Self(1);
    pub const Finished: Self = Self(2);
}
impl windows_core::imp::TypeKind for PackageDownloadProgressState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageDownloadProgressState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PackageDownloadProgressState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PackageDownloadProgressState",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageFieldMatchOption(pub i32);
impl PackageFieldMatchOption {
    pub const Equals: Self = Self(0);
    pub const EqualsCaseInsensitive: Self = Self(1);
    pub const StartsWithCaseInsensitive: Self = Self(2);
    pub const ContainsCaseInsensitive: Self = Self(3);
}
impl windows_core::imp::TypeKind for PackageFieldMatchOption {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageFieldMatchOption {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PackageFieldMatchOption;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PackageFieldMatchOption",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageInstallMode(pub i32);
impl PackageInstallMode {
    pub const Default: Self = Self(0);
    pub const Silent: Self = Self(1);
    pub const Interactive: Self = Self(2);
}
impl windows_core::imp::TypeKind for PackageInstallMode {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageInstallMode {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PackageInstallMode;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PackageInstallMode",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageInstallProgressState(pub i32);
impl PackageInstallProgressState {
    pub const Queued: Self = Self(0);
    pub const Downloading: Self = Self(1);
    pub const Installing: Self = Self(2);
    pub const PostInstall: Self = Self(3);
    pub const Finished: Self = Self(4);
}
impl windows_core::imp::TypeKind for PackageInstallProgressState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageInstallProgressState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PackageInstallProgressState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PackageInstallProgressState",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageInstallScope(pub i32);
impl PackageInstallScope {
    pub const Any: Self = Self(0);
    pub const User: Self = Self(1);
    pub const System: Self = Self(2);
    pub const UserOrUnknown: Self = Self(3);
    pub const SystemOrUnknown: Self = Self(4);
}
impl windows_core::imp::TypeKind for PackageInstallScope {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageInstallScope {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PackageInstallScope;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PackageInstallScope",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageInstallerInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageInstallerInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for PackageInstallerInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageInstallerInfo>();
}
unsafe impl windows_core::Interface for PackageInstallerInfo {
    type Vtable = <IPackageInstallerInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageInstallerInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageInstallerInfo {
    const NAME: &'static str = "Microsoft.Management.Deployment.PackageInstallerInfo";
}
unsafe impl Send for PackageInstallerInfo {}
unsafe impl Sync for PackageInstallerInfo {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageInstallerType(pub i32);
impl PackageInstallerType {
    pub const Unknown: Self = Self(0);
    pub const Inno: Self = Self(1);
    pub const Wix: Self = Self(2);
    pub const Msi: Self = Self(3);
    pub const Nullsoft: Self = Self(4);
    pub const Zip: Self = Self(5);
    pub const Msix: Self = Self(6);
    pub const Exe: Self = Self(7);
    pub const Burn: Self = Self(8);
    pub const MSStore: Self = Self(9);
    pub const Portable: Self = Self(10);
    pub const Font: Self = Self(11);
}
impl windows_core::imp::TypeKind for PackageInstallerType {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageInstallerType {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PackageInstallerType;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PackageInstallerType",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageManager(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageManager,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageManager {
    pub fn new() -> windows_core::Result<Self> {
        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
    }
    fn IActivationFactory<
        R,
        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            PackageManager,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn GetPackageCatalogs(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<PackageCatalogReference>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetPackageCatalogs)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetPredefinedPackageCatalog(
        &self,
        predefinedpackagecatalog: PredefinedPackageCatalog,
    ) -> windows_core::Result<PackageCatalogReference> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetPredefinedPackageCatalog)(
                windows_core::Interface::as_raw(self),
                predefinedpackagecatalog,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetLocalPackageCatalog(
        &self,
        localpackagecatalog: LocalPackageCatalog,
    ) -> windows_core::Result<PackageCatalogReference> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetLocalPackageCatalog)(
                windows_core::Interface::as_raw(self),
                localpackagecatalog,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetPackageCatalogByName(
        &self,
        catalogname: &windows_core::HSTRING,
    ) -> windows_core::Result<PackageCatalogReference> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetPackageCatalogByName)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(catalogname),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateCompositePackageCatalog<P0>(
        &self,
        options: P0,
    ) -> windows_core::Result<PackageCatalogReference>
    where
        P0: windows_core::Param<CreateCompositePackageCatalogOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateCompositePackageCatalog)(
                windows_core::Interface::as_raw(self),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn InstallPackageAsync<P0, P1>(
        &self,
        package: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<InstallResult, InstallProgress>,
    >
    where
        P0: windows_core::Param<CatalogPackage>,
        P1: windows_core::Param<InstallOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InstallPackageAsync)(
                windows_core::Interface::as_raw(self),
                package.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetInstallProgress<P0, P1>(
        &self,
        package: P0,
        cataloginfo: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<InstallResult, InstallProgress>,
    >
    where
        P0: windows_core::Param<CatalogPackage>,
        P1: windows_core::Param<PackageCatalogInfo>,
    {
        let this = &windows_core::Interface::cast::<IPackageManager2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetInstallProgress)(
                windows_core::Interface::as_raw(this),
                package.param().abi(),
                cataloginfo.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn UpgradePackageAsync<P0, P1>(
        &self,
        package: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<InstallResult, InstallProgress>,
    >
    where
        P0: windows_core::Param<CatalogPackage>,
        P1: windows_core::Param<InstallOptions>,
    {
        let this = &windows_core::Interface::cast::<IPackageManager3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).UpgradePackageAsync)(
                windows_core::Interface::as_raw(this),
                package.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn UninstallPackageAsync<P0, P1>(
        &self,
        package: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<UninstallResult, UninstallProgress>,
    >
    where
        P0: windows_core::Param<CatalogPackage>,
        P1: windows_core::Param<UninstallOptions>,
    {
        let this = &windows_core::Interface::cast::<IPackageManager3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).UninstallPackageAsync)(
                windows_core::Interface::as_raw(this),
                package.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetUninstallProgress<P0, P1>(
        &self,
        package: P0,
        cataloginfo: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<UninstallResult, UninstallProgress>,
    >
    where
        P0: windows_core::Param<CatalogPackage>,
        P1: windows_core::Param<PackageCatalogInfo>,
    {
        let this = &windows_core::Interface::cast::<IPackageManager3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetUninstallProgress)(
                windows_core::Interface::as_raw(this),
                package.param().abi(),
                cataloginfo.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn DownloadPackageAsync<P0, P1>(
        &self,
        package: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<DownloadResult, PackageDownloadProgress>,
    >
    where
        P0: windows_core::Param<CatalogPackage>,
        P1: windows_core::Param<DownloadOptions>,
    {
        let this = &windows_core::Interface::cast::<IPackageManager4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DownloadPackageAsync)(
                windows_core::Interface::as_raw(this),
                package.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetDownloadProgress<P0, P1>(
        &self,
        package: P0,
        cataloginfo: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<DownloadResult, PackageDownloadProgress>,
    >
    where
        P0: windows_core::Param<CatalogPackage>,
        P1: windows_core::Param<PackageCatalogInfo>,
    {
        let this = &windows_core::Interface::cast::<IPackageManager4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetDownloadProgress)(
                windows_core::Interface::as_raw(this),
                package.param().abi(),
                cataloginfo.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RepairPackageAsync<P0, P1>(
        &self,
        package: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<RepairResult, RepairProgress>,
    >
    where
        P0: windows_core::Param<CatalogPackage>,
        P1: windows_core::Param<RepairOptions>,
    {
        let this = &windows_core::Interface::cast::<IPackageManager5>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RepairPackageAsync)(
                windows_core::Interface::as_raw(this),
                package.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn AddPackageCatalogAsync<P0>(
        &self,
        options: P0,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<AddPackageCatalogResult, f64>,
    >
    where
        P0: windows_core::Param<AddPackageCatalogOptions>,
    {
        let this = &windows_core::Interface::cast::<IPackageManager6>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AddPackageCatalogAsync)(
                windows_core::Interface::as_raw(this),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RemovePackageCatalogAsync<P0>(
        &self,
        options: P0,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<RemovePackageCatalogResult, f64>,
    >
    where
        P0: windows_core::Param<RemovePackageCatalogOptions>,
    {
        let this = &windows_core::Interface::cast::<IPackageManager6>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RemovePackageCatalogAsync)(
                windows_core::Interface::as_raw(this),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Version(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IPackageManager7>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Version)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn EditPackageCatalog<P0>(
        &self,
        options: P0,
    ) -> windows_core::Result<EditPackageCatalogResult>
    where
        P0: windows_core::Param<EditPackageCatalogOptions>,
    {
        let this = &windows_core::Interface::cast::<IPackageManager8>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).EditPackageCatalog)(
                windows_core::Interface::as_raw(this),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for PackageManager {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageManager>();
}
unsafe impl windows_core::Interface for PackageManager {
    type Vtable = <IPackageManager as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageManager as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageManager {
    const NAME: &'static str = "Microsoft.Management.Deployment.PackageManager";
}
unsafe impl Send for PackageManager {}
unsafe impl Sync for PackageManager {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageMatchField(pub i32);
impl PackageMatchField {
    pub const CatalogDefault: Self = Self(0);
    pub const Id: Self = Self(1);
    pub const Name: Self = Self(2);
    pub const Moniker: Self = Self(3);
    pub const Command: Self = Self(4);
    pub const Tag: Self = Self(5);
    pub const PackageFamilyName: Self = Self(6);
    pub const ProductCode: Self = Self(7);
}
impl windows_core::imp::TypeKind for PackageMatchField {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageMatchField {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PackageMatchField;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PackageMatchField",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageMatchFilter(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageMatchFilter,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageMatchFilter {
    pub fn new() -> windows_core::Result<Self> {
        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
    }
    fn IActivationFactory<
        R,
        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            PackageMatchFilter,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn Option(&self) -> windows_core::Result<PackageFieldMatchOption> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Option)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetOption(&self, value: PackageFieldMatchOption) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetOption)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Field(&self) -> windows_core::Result<PackageMatchField> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Field)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetField(&self, value: PackageMatchField) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetField)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Value(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Value)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetValue(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetValue)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for PackageMatchFilter {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageMatchFilter>();
}
unsafe impl windows_core::Interface for PackageMatchFilter {
    type Vtable = <IPackageMatchFilter as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageMatchFilter as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageMatchFilter {
    const NAME: &'static str = "Microsoft.Management.Deployment.PackageMatchFilter";
}
unsafe impl Send for PackageMatchFilter {}
unsafe impl Sync for PackageMatchFilter {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageRepairProgressState(pub i32);
impl PackageRepairProgressState {
    pub const Queued: Self = Self(0);
    pub const Repairing: Self = Self(1);
    pub const PostRepair: Self = Self(2);
    pub const Finished: Self = Self(3);
}
impl windows_core::imp::TypeKind for PackageRepairProgressState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageRepairProgressState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PackageRepairProgressState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PackageRepairProgressState",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageUninstallProgressState(pub i32);
impl PackageUninstallProgressState {
    pub const Queued: Self = Self(0);
    pub const Uninstalling: Self = Self(1);
    pub const PostUninstall: Self = Self(2);
    pub const Finished: Self = Self(3);
}
impl windows_core::imp::TypeKind for PackageUninstallProgressState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageUninstallProgressState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PackageUninstallProgressState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PackageUninstallProgressState",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageVersionId(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageVersionId,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageVersionId {
    pub fn PackageCatalogId(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageCatalogId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Version(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Version)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Channel(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Channel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
}
impl windows_core::RuntimeType for PackageVersionId {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageVersionId>();
}
unsafe impl windows_core::Interface for PackageVersionId {
    type Vtable = <IPackageVersionId as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageVersionId as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageVersionId {
    const NAME: &'static str = "Microsoft.Management.Deployment.PackageVersionId";
}
unsafe impl Send for PackageVersionId {}
unsafe impl Sync for PackageVersionId {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageVersionInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageVersionInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageVersionInfo {
    pub fn GetMetadata(
        &self,
        metadatafield: PackageVersionMetadataField,
    ) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetMetadata)(
                windows_core::Interface::as_raw(self),
                metadatafield,
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn DisplayName(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DisplayName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Version(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Version)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Channel(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Channel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PackageFamilyNames(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageFamilyNames)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ProductCodes(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProductCodes)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PackageCatalog(&self) -> windows_core::Result<PackageCatalog> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageCatalog)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CompareToVersion(
        &self,
        versionstring: &windows_core::HSTRING,
    ) -> windows_core::Result<CompareResult> {
        let this = &windows_core::Interface::cast::<IPackageVersionInfo2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CompareToVersion)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(versionstring),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn HasApplicableInstaller<P0>(&self, options: P0) -> windows_core::Result<bool>
    where
        P0: windows_core::Param<InstallOptions>,
    {
        let this = &windows_core::Interface::cast::<IPackageVersionInfo3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).HasApplicableInstaller)(
                windows_core::Interface::as_raw(this),
                options.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Publisher(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IPackageVersionInfo3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Publisher)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn GetCatalogPackageMetadata(&self) -> windows_core::Result<CatalogPackageMetadata> {
        let this = &windows_core::Interface::cast::<IPackageVersionInfo4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetCatalogPackageMetadata)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetCatalogPackageMetadata2(
        &self,
        preferredlocale: &windows_core::HSTRING,
    ) -> windows_core::Result<CatalogPackageMetadata> {
        let this = &windows_core::Interface::cast::<IPackageVersionInfo4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetCatalogPackageMetadata2)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(preferredlocale),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetApplicableInstaller<P0>(
        &self,
        options: P0,
    ) -> windows_core::Result<PackageInstallerInfo>
    where
        P0: windows_core::Param<InstallOptions>,
    {
        let this = &windows_core::Interface::cast::<IPackageVersionInfo4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetApplicableInstaller)(
                windows_core::Interface::as_raw(this),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for PackageVersionInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageVersionInfo>();
}
unsafe impl windows_core::Interface for PackageVersionInfo {
    type Vtable = <IPackageVersionInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageVersionInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageVersionInfo {
    const NAME: &'static str = "Microsoft.Management.Deployment.PackageVersionInfo";
}
unsafe impl Send for PackageVersionInfo {}
unsafe impl Sync for PackageVersionInfo {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageVersionMetadataField(pub i32);
impl PackageVersionMetadataField {
    pub const InstallerType: Self = Self(0);
    pub const InstalledScope: Self = Self(1);
    pub const InstalledLocation: Self = Self(2);
    pub const StandardUninstallCommand: Self = Self(3);
    pub const SilentUninstallCommand: Self = Self(4);
    pub const PublisherDisplayName: Self = Self(5);
}
impl windows_core::imp::TypeKind for PackageVersionMetadataField {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageVersionMetadataField {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PackageVersionMetadataField;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PackageVersionMetadataField",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PredefinedPackageCatalog(pub i32);
impl PredefinedPackageCatalog {
    pub const OpenWindowsCatalog: Self = Self(0);
    pub const MicrosoftStore: Self = Self(1);
    pub const DesktopFrameworks: Self = Self(2);
    pub const OpenWindowsCatalogFont: Self = Self(3);
}
impl windows_core::imp::TypeKind for PredefinedPackageCatalog {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PredefinedPackageCatalog {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PredefinedPackageCatalog;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PredefinedPackageCatalog",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ProcessorArchitecture(pub i32);
impl ProcessorArchitecture {
    pub const X86: Self = Self(0);
    pub const Arm: Self = Self(5);
    pub const X64: Self = Self(9);
    pub const Neutral: Self = Self(11);
    pub const Arm64: Self = Self(12);
    pub const X86OnArm64: Self = Self(14);
    pub const Unknown: Self = Self(65535);
}
impl windows_core::imp::TypeKind for ProcessorArchitecture {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ProcessorArchitecture {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.System.ProcessorArchitecture;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.System.ProcessorArchitecture");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefreshPackageCatalogResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    RefreshPackageCatalogResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for RefreshPackageCatalogResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IRefreshPackageCatalogResult>();
}
unsafe impl windows_core::Interface for RefreshPackageCatalogResult {
    type Vtable = <IRefreshPackageCatalogResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IRefreshPackageCatalogResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for RefreshPackageCatalogResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.RefreshPackageCatalogResult";
}
unsafe impl Send for RefreshPackageCatalogResult {}
unsafe impl Sync for RefreshPackageCatalogResult {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemovePackageCatalogOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    RemovePackageCatalogOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for RemovePackageCatalogOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IRemovePackageCatalogOptions>();
}
unsafe impl windows_core::Interface for RemovePackageCatalogOptions {
    type Vtable = <IRemovePackageCatalogOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IRemovePackageCatalogOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for RemovePackageCatalogOptions {
    const NAME: &'static str = "Microsoft.Management.Deployment.RemovePackageCatalogOptions";
}
unsafe impl Send for RemovePackageCatalogOptions {}
unsafe impl Sync for RemovePackageCatalogOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemovePackageCatalogResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    RemovePackageCatalogResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for RemovePackageCatalogResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IRemovePackageCatalogResult>();
}
unsafe impl windows_core::Interface for RemovePackageCatalogResult {
    type Vtable = <IRemovePackageCatalogResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IRemovePackageCatalogResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for RemovePackageCatalogResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.RemovePackageCatalogResult";
}
unsafe impl Send for RemovePackageCatalogResult {}
unsafe impl Sync for RemovePackageCatalogResult {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepairOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    RepairOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for RepairOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IRepairOptions>();
}
unsafe impl windows_core::Interface for RepairOptions {
    type Vtable = <IRepairOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IRepairOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for RepairOptions {
    const NAME: &'static str = "Microsoft.Management.Deployment.RepairOptions";
}
unsafe impl Send for RepairOptions {}
unsafe impl Sync for RepairOptions {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RepairProgress {
    pub State: PackageRepairProgressState,
    pub RepairCompletionProgress: f64,
}
impl windows_core::imp::TypeKind for RepairProgress {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for RepairProgress {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Microsoft.Management.Deployment.RepairProgress;enum(Microsoft.Management.Deployment.PackageRepairProgressState;i4);f8)") ;
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.RepairProgress",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepairResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    RepairResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for RepairResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IRepairResult>();
}
unsafe impl windows_core::Interface for RepairResult {
    type Vtable = <IRepairResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IRepairResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for RepairResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.RepairResult";
}
unsafe impl Send for RepairResult {}
unsafe impl Sync for RepairResult {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceAgreement(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    SourceAgreement,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for SourceAgreement {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ISourceAgreement>();
}
unsafe impl windows_core::Interface for SourceAgreement {
    type Vtable = <ISourceAgreement as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ISourceAgreement as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for SourceAgreement {
    const NAME: &'static str = "Microsoft.Management.Deployment.SourceAgreement";
}
unsafe impl Send for SourceAgreement {}
unsafe impl Sync for SourceAgreement {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UninstallOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    UninstallOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for UninstallOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IUninstallOptions>();
}
unsafe impl windows_core::Interface for UninstallOptions {
    type Vtable = <IUninstallOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IUninstallOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for UninstallOptions {
    const NAME: &'static str = "Microsoft.Management.Deployment.UninstallOptions";
}
unsafe impl Send for UninstallOptions {}
unsafe impl Sync for UninstallOptions {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UninstallProgress {
    pub State: PackageUninstallProgressState,
    pub UninstallationProgress: f64,
}
impl windows_core::imp::TypeKind for UninstallProgress {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for UninstallProgress {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Microsoft.Management.Deployment.UninstallProgress;enum(Microsoft.Management.Deployment.PackageUninstallProgressState;i4);f8)") ;
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.UninstallProgress",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UninstallResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    UninstallResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for UninstallResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IUninstallResult>();
}
unsafe impl windows_core::Interface for UninstallResult {
    type Vtable = <IUninstallResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IUninstallResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for UninstallResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.UninstallResult";
}
unsafe impl Send for UninstallResult {}
unsafe impl Sync for UninstallResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WindowsPlatform(pub i32);
impl WindowsPlatform {
    pub const Unknown: Self = Self(0);
    pub const Universal: Self = Self(1);
    pub const Desktop: Self = Self(2);
    pub const IoT: Self = Self(3);
    pub const Team: Self = Self(4);
    pub const Holographic: Self = Self(5);
}
impl windows_core::imp::TypeKind for WindowsPlatform {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for WindowsPlatform {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.WindowsPlatform;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.WindowsPlatform",
    );
}
