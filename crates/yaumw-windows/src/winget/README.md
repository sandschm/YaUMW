# winget bindings

`bindings.rs` is generated from `Microsoft.Management.Deployment.winmd`, which is part of the App
Installer (`(Get-AppxPackage Microsoft.DesktopAppInstaller).InstallLocation`) and belongs to
[winget-cli](https://github.com/microsoft/winget-cli) (MIT license).

To generate it again, call `windows_bindgen::bindgen` (version 0.104) with these arguments, where
every type has the prefix `Microsoft.Management.Deployment.`:

```text
--in Microsoft.Management.Deployment.winmd default --out bindings.rs --full
--rustfmt max_width=100 --filter
PackageManager FindPackagesOptions FindPackagesResult FindPackagesResultStatus MatchResult
PackageMatchFilter CreateCompositePackageCatalogOptions ConnectResult ConnectResultStatus
PackageCatalog PackageCatalogInfo PackageCatalogReference InstallOptions InstallResult
InstallResultStatus DownloadOptions DownloadResult DownloadResultStatus CatalogPackage
PackageVersionInfo PackageVersionId
```

At run time the file `Microsoft.Management.Deployment.winmd` from `metadata` has to be next to the
program, because Windows uses it to talk to winget across processes. `crates/yaumw/build.rs` puts it
there.
