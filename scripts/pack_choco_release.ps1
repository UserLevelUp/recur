[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Version,

    [string]$ZipPath,

    [string]$OutputDirectory = "artifacts/choco"
)

$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$requestedVersion = $Version.Trim()
$normalizedVersion = $requestedVersion
if ($normalizedVersion.StartsWith('v')) {
    $normalizedVersion = $normalizedVersion.Substring(1)
}
if ($normalizedVersion -match '^[A-Za-z]\.(.+)$') {
    $normalizedVersion = $Matches[1]
}

$source = Join-Path $repoRoot 'choco'
[xml]$metadata = Get-Content -LiteralPath (Join-Path $source 'recur.nuspec') -Raw
if ($normalizedVersion -notmatch '^\d+\.\d+\.\d+$' -or
    $metadata.package.metadata.id -cne 'recur' -or
    $metadata.package.metadata.version -ne $normalizedVersion -or
    (Get-Content -LiteralPath (Join-Path $repoRoot 'VERSION') -Raw).Trim() -ne "a.$normalizedVersion") {
    throw "Release version $requestedVersion must agree with VERSION and choco/recur.nuspec."
}

$tag = "v$normalizedVersion"
$outputDir = if ([IO.Path]::IsPathRooted($OutputDirectory)) { $OutputDirectory } else { Join-Path $repoRoot $OutputDirectory }
$outputDir = [IO.Directory]::CreateDirectory($outputDir).FullName
if ($outputDir.TrimEnd('\', '/') -eq $source -or (Get-ChildItem -LiteralPath $outputDir -File -Filter '*.nupkg' -Force)) {
    throw "Use a clean package output directory separate from choco: $outputDir"
}

# Only the package inputs go into staging. Never copy a previous .nupkg or ZIP.
$tempRoot = Join-Path $repoRoot (".tmp/choco-pack-" + $normalizedVersion + "-" + [guid]::NewGuid().ToString("N"))
$tempChoco = Join-Path $tempRoot "choco"
try {
    $tools = Join-Path $tempChoco 'tools'
    New-Item -ItemType Directory -Path $tools -Force | Out-Null
    $nuspecPath = Join-Path $tempChoco 'recur.nuspec'
    Copy-Item -LiteralPath (Join-Path $source 'recur.nuspec') -Destination $nuspecPath
    foreach ($file in @('chocolateyInstall.ps1', 'chocolateyUninstall.ps1', 'LICENSE.txt')) {
        Copy-Item -LiteralPath (Join-Path $source "tools/$file") -Destination $tools
    }
    if ($ZipPath) {
        $resolvedZip = (Resolve-Path -LiteralPath $ZipPath).Path
    } else {
        $zipName = "recur-$tag-x86_64-pc-windows-msvc.zip"
        $zipUrl = "https://github.com/UserLevelUp/recur/releases/download/$tag/$zipName"
        $resolvedZip = Join-Path $tempRoot $zipName
        Invoke-WebRequest -Uri $zipUrl -OutFile $resolvedZip
    }

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [IO.Compression.ZipFile]::OpenRead($resolvedZip)
    try {
        $expected = @('README.md', 'recur.exe', 'recur-git.exe', 'recur-lang.exe', 'recur-reveal.exe',
                      'recur-trace-id.exe', 'recur-version.exe', 'recur-warp.exe', 'recur-watch.exe')
        $files = @($archive.Entries | ForEach-Object { $_.FullName })
        if ($files.Count -ne $expected.Count -or (Compare-Object $expected $files -CaseSensitive) -or
            ($archive.Entries | Where-Object { $_.Length -eq 0 })) {
            throw 'Expected README.md and all eight Recur executables at the Windows ZIP root.'
        }
        $hash = (Get-FileHash -LiteralPath $resolvedZip -Algorithm SHA256).Hash
    } finally {
        $archive.Dispose()
    }
    $installPath = Join-Path $tools 'chocolateyInstall.ps1'
    $install = Get-Content -LiteralPath $installPath -Raw
    if ([regex]::Matches($install, '%CHECKSUM64%').Count -ne 1) {
        throw 'Expected one checksum placeholder in chocolateyInstall.ps1.'
    }
    Set-Content -LiteralPath $installPath -Value $install.Replace('%CHECKSUM64%', $hash) -NoNewline -Encoding UTF8

    choco pack $nuspecPath --version $normalizedVersion --output-directory $tempRoot | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "Chocolatey pack failed with exit code $LASTEXITCODE" }

    $packageName = "recur.$normalizedVersion.nupkg"
    $packagePath = Join-Path $outputDir $packageName
    [IO.File]::Copy((Join-Path $tempRoot $packageName), $packagePath)
    Write-Host "Requested version $requestedVersion"
    Write-Host "Normalized package version $normalizedVersion"
    Write-Host "Created $packagePath"
    Write-Host "Windows ZIP SHA256 $hash"
    Write-Host "Package SHA256 $((Get-FileHash -LiteralPath $packagePath -Algorithm SHA256).Hash)"
} finally {
    if (Test-Path $tempRoot) {
        $resolvedTemp = (Resolve-Path -LiteralPath $tempRoot).Path
        $allowedTemp = [IO.Path]::GetFullPath((Join-Path $repoRoot '.tmp')) + [IO.Path]::DirectorySeparatorChar
        if (-not $resolvedTemp.StartsWith($allowedTemp, [StringComparison]::OrdinalIgnoreCase)) {
            throw "Refusing cleanup outside the repository .tmp directory: $resolvedTemp"
        }
        Remove-Item -LiteralPath $resolvedTemp -Recurse -Force
    }
}
