# Builds dist\YaUMW-<version>-x64.zip and, if Inno Setup 6 is installed, the
# installer dist\YaUMW-<version>-x64-Setup.exe. Neither of them is signed.
#
# Usage: powershell -ExecutionPolicy Bypass -File packaging\package.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
Set-Location $root

$target = 'x86_64-pc-windows-msvc'
# Keeps the folders of the developer out of the published program and makes it
# independent of the Visual C++ runtime. The unit separator allows spaces.
$env:CARGO_ENCODED_RUSTFLAGS = @(
    "--remap-path-prefix=$HOME=~"
    "--remap-path-prefix=$root=yaumw"
    '-Ctarget-feature=+crt-static'
) -join [char] 0x1f
$metadata = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
$version = $metadata.packages[0].version
cargo build --locked --release --package yaumw --target $target
if ($LASTEXITCODE) { throw 'The build failed' }

$name = "YaUMW-$version-x64"
$folder = Join-Path $root "dist\$name"
if (Test-Path $folder) { Remove-Item $folder -Recurse }
[void] (New-Item $folder -ItemType Directory -Force)
$build = Join-Path $metadata.target_directory "$target\release"
foreach ($file in 'YaUMW.exe', 'yaumw-cli.exe', 'Microsoft.Management.Deployment.winmd') {
    Copy-Item (Join-Path $build $file) $folder
}
& "$PSScriptRoot\licenses.ps1" (Join-Path $folder 'Licenses.txt') $target

$archive = "$folder.zip"
Compress-Archive $folder $archive -Force
$results = @($archive)

$compiler = "$env:LOCALAPPDATA\Programs", ${env:ProgramFiles(x86)}, $env:ProgramFiles |
    ForEach-Object { Join-Path $_ 'Inno Setup 6\ISCC.exe' } |
    Where-Object { Test-Path $_ } |
    Select-Object -First 1
if ($compiler) {
    & $compiler /Q "/DVersion=$version" "/DSource=$folder" "/DOutput=$root\dist" "$PSScriptRoot\installer.iss"
    if ($LASTEXITCODE) { throw 'The installer could not be built' }
    $results += "$folder-Setup.exe"
} else {
    Write-Warning 'No installer was built, because Inno Setup 6 is missing'
}
Get-FileHash $results -Algorithm SHA256 | ForEach-Object { "$($_.Hash.ToLower())  $(Split-Path $_.Path -Leaf)" }
