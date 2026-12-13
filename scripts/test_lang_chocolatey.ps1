[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$ZipPath,
    [Parameter(Mandatory = $true)][string]$PackagePath,
    [Parameter(Mandatory = $true)][string]$OutputDirectory
)
$ErrorActionPreference = 'Stop'
# Exercise the actual packed scripts with Chocolatey helpers mocked. No install,
# download, shim mutation, elevated action or uninstallation takes place.
$zip = (Resolve-Path -LiteralPath $ZipPath).Path
$package = (Resolve-Path -LiteralPath $PackagePath).Path
$work = (New-Item -ItemType Directory -Path $OutputDirectory).FullName
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::ExtractToDirectory($package, $work)
$tools = Join-Path $work 'tools'
$expected = @('recur-git', 'recur-lang', 'recur-reveal', 'recur-trace-id', 'recur-version', 'recur-warp', 'recur-watch')
$releaseVersion = (Get-Content -LiteralPath (Join-Path $PSScriptRoot '../VERSION') -Raw).Trim() -replace '^a\.', ''
[xml]$metadata = Get-Content -LiteralPath (Join-Path $work 'recur.nuspec') -Raw
if ($metadata.package.metadata.id -cne 'recur' -or $metadata.package.metadata.version -ne $releaseVersion) {
    throw 'Nuspec ID or version differs from this release'
}
$toolFiles = @(Get-ChildItem -LiteralPath $tools -Force | Select-Object -ExpandProperty Name)
if (Compare-Object @('LICENSE.txt', 'chocolateyInstall.ps1', 'chocolateyUninstall.ps1') $toolFiles -CaseSensitive) {
    throw 'Unexpected files in the packed tools directory'
}
[IO.Compression.ZipFile]::ExtractToDirectory($zip, $tools)
$script:installed = @()
$script:uninstalled = @()
$script:expectedHash = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash
$script:downloadChecked = $false
function Install-ChocolateyZipPackage {
    param($packageName, $unzipLocation, $url64bit, $checksumType64, $checksum64)
    if ($packageName -ne 'recur' -or $checksumType64 -ne 'sha256' -or $checksum64 -ne $script:expectedHash) {
        throw 'Packed installer does not bind the tested archive checksum'
    }
    if ($url64bit -cne "https://github.com/userlevelup/recur/releases/download/v$releaseVersion/recur-v$releaseVersion-x86_64-pc-windows-msvc.zip") {
        throw "Unexpected package URL: $url64bit"
    }
    if ($unzipLocation -ne $tools) { throw "Unexpected extraction directory: $unzipLocation" }
    $script:downloadChecked = $true
}
function Install-BinFile {
    param($Name, $Path)
    if ($Path -ne (Join-Path $tools "$Name.exe") -or -not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "Missing or mismatched binary for shim $Name"
    }
    $script:installed += $Name
}
function Uninstall-BinFile {
    param($Name)
    $script:uninstalled += $Name
}
$previousVersion = $env:chocolateyPackageVersion
try {
    $env:chocolateyPackageVersion = $releaseVersion
    # Exercise a missing companion using only the smoke test's extracted copy.
    $traceBinary = Join-Path $tools 'recur-trace-id.exe'
    $heldBinary = Join-Path $work 'recur-trace-id.exe'
    Move-Item -LiteralPath $traceBinary -Destination $heldBinary
    try {
        . (Join-Path $tools 'chocolateyInstall.ps1')
        throw 'Incomplete archive was accepted'
    } catch {
        if ($_.Exception.Message -notlike 'Missing required executable recur-trace-id.exe*') { throw }
        if ($script:installed.Count -ne 0) { throw 'Incomplete archive created partial shims' }
    } finally {
        Move-Item -LiteralPath $heldBinary -Destination $traceBinary
    }
    $script:downloadChecked = $false
    . (Join-Path $tools 'chocolateyInstall.ps1')
    . (Join-Path $tools 'chocolateyUninstall.ps1')
} finally {
    $env:chocolateyPackageVersion = $previousVersion
}
if (-not $script:downloadChecked) { throw 'Download/checksum helper was not exercised' }
if (($script:installed | Sort-Object) -join ',' -ne ($expected -join ',')) { throw 'Install shim set differs' }
if (($script:uninstalled | Sort-Object) -join ',' -ne ($expected -join ',')) { throw 'Uninstall shim set differs' }
$report = [ordered]@{
    schema = 'recur-lang-chocolatey-smoke-v1'
    version = $releaseVersion
    archive_sha256 = $script:expectedHash
    package_sha256 = (Get-FileHash -LiteralPath $package -Algorithm SHA256).Hash
    installed_shims = $script:installed
    uninstalled_shims = $script:uninstalled
    missing_companion_rejected = 'recur-trace-id'
    helper_mode = 'mocked; no installation or publication'
}
$report | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $work 'chocolatey-smoke.json')
Write-Output 'PASS: packed version, URL/checksum binding, missing companion rejection and seven companion install/uninstall shims'
