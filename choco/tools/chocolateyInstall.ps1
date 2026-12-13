$ErrorActionPreference = 'Stop'

$packageName = 'recur'
$version = $env:chocolateyPackageVersion

$url64 = "https://github.com/userlevelup/recur/releases/download/v${version}/recur-v${version}-x86_64-pc-windows-msvc.zip"

$installDir = "$(Split-Path -Parent $MyInvocation.MyCommand.Definition)"

$packageArgs = @{
    packageName    = $packageName
    unzipLocation  = $installDir
    url64bit       = $url64
    checksumType64 = 'sha256'
    checksum64     = '%CHECKSUM64%'
}

if ($packageArgs.checksum64 -notmatch '^[a-fA-F0-9]{64}$') {
    throw 'Missing or invalid Windows archive SHA-256. Rebuild with pack_choco_release.ps1.'
}
Install-ChocolateyZipPackage @packageArgs

# Chocolatey handles recur.exe. Check the entire bundle before creating any companion shim.
$companions = @('recur-git', 'recur-lang', 'recur-reveal', 'recur-trace-id', 'recur-version', 'recur-warp', 'recur-watch')
foreach ($binary in (@('recur') + $companions)) {
    if (-not (Test-Path -LiteralPath (Join-Path $installDir "$binary.exe") -PathType Leaf)) {
        throw "Missing required executable $binary.exe in the Recur Windows archive."
    }
}
foreach ($binary in $companions) {
    Install-BinFile -Name $binary -Path (Join-Path $installDir "$binary.exe")
}
