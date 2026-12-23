# Collects the license texts of everything that ends up in the program.
#
# Usage: licenses.ps1 <output file> <target>
param(
    [Parameter(Mandatory)] [string] $Output,
    [Parameter(Mandatory)] [string] $Target
)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)

$licenseFile = '^(licen[cs]e|copying|copyright|notice|unlicense|ofl|ufl)'
# Source files may carry such names as well.
$textSuffixes = '', '.md', '.txt', '.mit', '.apache', '.bsd', '.zlib', '.license'
# Folders of a package that hold license texts besides its root.
$subfolders = '.', 'fonts', 'license', 'licenses'
$rule = '=' * 78

function Read-Text([string] $path) {
    [IO.File]::ReadAllText($path).Replace("`r`n", "`n").Trim()
}

function Get-LicenseTexts([string] $root) {
    foreach ($folder in $subfolders) {
        $path = Join-Path $root $folder
        if (-not (Test-Path $path)) { continue }
        Get-ChildItem $path -File |
            Where-Object { $_.Name -match $licenseFile -and $textSuffixes -contains $_.Extension.ToLower() } |
            Sort-Object Name |
            ForEach-Object { Read-Text $_.FullName } |
            Where-Object { $_ }
    }
}

# Neither tests nor build scripts nor macros are part of the program.
$tree = cargo tree --locked --package yaumw --target $Target --edges 'normal,no-proc-macro' --prefix none --format '{p}|{l}|{r}'
if ($LASTEXITCODE) { throw 'cargo tree failed' }
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
$sources = Get-ChildItem (Join-Path $cargoHome 'registry\src') -Directory

$usersByText = New-Object 'System.Collections.Specialized.OrderedDictionary' ([StringComparer]::Ordinal)
function Add-User([string] $text, [string] $user) {
    if (-not $usersByText.Contains($text)) { $usersByText[$text] = New-Object 'System.Collections.Generic.List[string]' }
    $usersByText[$text].Add($user)
}

$withoutText = @()
$packages = $tree -replace ' \(\*\)$', '' | Where-Object { $_ -and $_ -notmatch '^yaumw' } | Sort-Object -Unique
foreach ($package in $packages) {
    $id, $license, $repository = $package.Split('|')
    $name, $version = $id.Split(' ')[0, 1]
    $version = $version.TrimStart('v')
    $title = "$name $version ($license) $repository".Trim()
    $root = $sources | ForEach-Object { Join-Path $_.FullName "$name-$version" } | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $root) { throw "The source code of $title is missing" }
    $texts = @(Get-LicenseTexts $root)
    if (-not $texts) {
        if ($license -notmatch 'MIT|Apache-2\.0') { throw "The license text of $title is missing" }
        $withoutText += $title
    }
    foreach ($text in $texts) { Add-User $text $title }
}

# The standard library is part of every Rust program.
$rust = Join-Path (rustc --print sysroot) 'share\doc\rust'
$page = Read-Text (Join-Path $rust 'COPYRIGHT-library.html')
$page = $page -replace '(?s)<(style|script|head)\b.*?</\1>', '' -replace '<[^>]+>', ''
$page = [Net.WebUtility]::HtmlDecode($page) -replace '\n\s*\n+', "`n`n"
$standard = 'MIT.txt', 'Apache-2.0.txt' | ForEach-Object { Read-Text (Join-Path $rust "licenses\$_") }
foreach ($text in @($page.Trim()) + $standard) { Add-User $text 'Rust standard library https://www.rust-lang.org' }
Add-User (Read-Text 'crates\yaumw-windows\metadata\LICENSE') 'Microsoft.Management.Deployment.winmd (MIT) https://github.com/microsoft/winget-cli'

$parts = @(
    "YaUMW`n`n$(Read-Text 'LICENSE')"
    "Libraries`n`nYaUMW contains the following libraries. Their source code is available at the addresses given here and at https://crates.io."
)
foreach ($text in $usersByText.Keys) { $parts += ($usersByText[$text] -join "`n") + "`n`n" + $text }
if ($withoutText) {
    $parts += "These libraries state their license, but do not ship a text of their own:`n`n" +
        ($withoutText -join "`n") + "`n`nDepending on what they state, one of these texts applies:`n`n" + ($standard -join "`n`n")
}
[IO.File]::WriteAllText($Output, ($parts -join "`n`n$rule`n`n") + "`n")
"$(@($packages).Count) libraries, $($usersByText.Count) texts, $($withoutText.Count) without a text of their own"
