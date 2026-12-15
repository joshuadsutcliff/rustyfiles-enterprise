<#
.SYNOPSIS
    Builds the hardened RustyFiles Enterprise MSI installer using WiX Toolset v4.

.DESCRIPTION
    Compiles rf-app with --no-default-features --features enterprise (unless -BinDir
    or -SkipBuild is supplied), verifies the WiX v4 CLI and WixToolset.Util.wixext,
    builds RustyFilesEnterprise-<version>-x64.msi, and writes SHA256SUMS.txt.

.PARAMETER BinDir
    Optional directory containing pre-built rustyfiles.exe and directlook.exe.
    When omitted, runs cargo build --release --locked --no-default-features --features enterprise -p rf-app.

.PARAMETER Version
    Optional semantic version string (for example 1.2.2). Defaults to [workspace.package].version in Cargo.toml.

.PARAMETER OutDir
    Output directory for the MSI and SHA256SUMS.txt. Defaults to <RepoRoot>\dist\enterprise.

.PARAMETER SkipBuild
    Skip cargo build and use <RepoRoot>\target\release directly.
#>
[CmdletBinding()]
param(
    [string]$BinDir,
    [string]$Version,
    [string]$OutDir,
    [switch]$SkipBuild
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..\..")).Path
$WixDir = Join-Path $RepoRoot "packaging\enterprise\wix"
$AssetsDir = Join-Path $RepoRoot "crates\rf-app\assets"

# 1. Resolve version
if ([string]::IsNullOrWhiteSpace($Version)) {
    $CargoTomlPath = Join-Path $RepoRoot "Cargo.toml"
    $CargoContent = Get-Content -Path $CargoTomlPath -Raw
    if ($CargoContent -match '(?ms)\[workspace\.package\].*?^\s*version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        throw "Unable to determine workspace version from $CargoTomlPath. Pass -Version explicitly."
    }
}

# MSI ProductVersion requires 3 or 4 numeric dot-separated fields (strip pre-release suffix).
$NumericBase = ($Version -split '-', 2)[0]
$Parts = $NumericBase -split '\.'
if ($Parts.Count -lt 3 -or $Parts.Count -gt 4) {
    throw "Invalid version '$Version' for MSI ProductVersion. Expected major.minor.patch[.build]."
}
foreach ($p in $Parts) {
    if ($p -notmatch '^\d+$') {
        throw "Invalid numeric version component '$p' in '$Version'."
    }
}
$MsiVersion = if ($Parts.Count -eq 3) { "$NumericBase.0" } else { $NumericBase }

if ([string]::IsNullOrWhiteSpace($OutDir)) {
    $OutDir = Join-Path $RepoRoot "dist\enterprise"
}

# 2. Build or locate hardened binaries
if ([string]::IsNullOrWhiteSpace($BinDir)) {
    $BinDir = Join-Path $RepoRoot "target\release"
    if (-not $SkipBuild) {
        Write-Host "Building hardened Enterprise binaries..."
        Push-Location $RepoRoot
        try {
            & cargo build --release --locked --no-default-features --features enterprise -p rf-app
            if ($LASTEXITCODE -ne 0) {
                throw "cargo build failed with exit code $LASTEXITCODE."
            }
        } finally {
            Pop-Location
        }
    }
}

$ResolvedBinDir = (Resolve-Path $BinDir).Path
$RustyFilesExe = Join-Path $ResolvedBinDir "rustyfiles.exe"
$DirectLookExe = Join-Path $ResolvedBinDir "directlook.exe"

foreach ($exe in @($RustyFilesExe, $DirectLookExe)) {
    if (-not (Test-Path -Path $exe -PathType Leaf)) {
        throw "Required binary not found: $exe"
    }
}

# 3. Verify WiX v4 CLI and WixToolset.Util.wixext
$WixCmd = Get-Command wix -ErrorAction SilentlyContinue
if (-not $WixCmd) {
    throw "WiX v4 CLI ('wix') not found on PATH. Install with: dotnet tool install --global wix --version 4.0.6"
}

$WixVersionRaw = (& wix --version 2>&1 | Select-Object -First 1).ToString().Trim()
if ($WixVersionRaw -notmatch '^4\.') {
    throw "WiX v4 is required, but found '$WixVersionRaw'. Install WiX v4 with: dotnet tool install --global wix --version 4.0.6"
}

$UtilInstalled = $false
$PrevErrorActionPreference = $ErrorActionPreference
try {
    $ErrorActionPreference = "Continue"
    foreach ($scopeFlag in @("", "-g")) {
        $extList = if ($scopeFlag) { & wix extension list $scopeFlag 2>$null } else { & wix extension list 2>$null }
        if ($LASTEXITCODE -eq 0 -and ($extList -match 'WixToolset\.Util\.wixext')) {
            $UtilInstalled = $true
            break
        }
    }
} finally {
    $ErrorActionPreference = $PrevErrorActionPreference
}
if (-not $UtilInstalled) {
    $WixSemVer = ($WixVersionRaw -split '\+', 2)[0]
    throw "WixToolset.Util.wixext is not installed. Install with: wix extension add -g WixToolset.Util.wixext/$WixSemVer"
}

# 4. Build MSI
New-Item -ItemType Directory -Path $OutDir -Force | Out-Null
$ResolvedOutDir = (Resolve-Path $OutDir).Path
$MsiName = "RustyFilesEnterprise-$Version-x64.msi"
$MsiPath = Join-Path $ResolvedOutDir $MsiName

Write-Host "Building $MsiPath (ProductVersion=$MsiVersion)..."
& wix build `
    (Join-Path $WixDir "RustyFilesEnterprise.wxs") `
    (Join-Path $WixDir "CloseApps.wxs") `
    -arch x64 `
    -ext WixToolset.Util.wixext `
    -d "BinDir=$ResolvedBinDir" `
    -d "AssetsDir=$AssetsDir" `
    -d "ProductVersion=$MsiVersion" `
    -o $MsiPath

if ($LASTEXITCODE -ne 0) {
    throw "wix build failed with exit code $LASTEXITCODE."
}

# 5. Generate SHA256SUMS.txt
$Hash = (Get-FileHash -Path $MsiPath -Algorithm SHA256).Hash.ToLowerInvariant()
$SumsPath = Join-Path $ResolvedOutDir "SHA256SUMS.txt"
[System.IO.File]::WriteAllText($SumsPath, "$Hash  $MsiName`n", [System.Text.UTF8Encoding]::new($false))

Write-Host "Built MSI: $MsiPath"
Write-Host "SHA256SUMS: $SumsPath"
