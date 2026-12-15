<#
.SYNOPSIS
    Authenticode-signs and verifies RustyFiles Enterprise binaries and MSI installers
    using an organization's internal AD CS code-signing certificate.

.DESCRIPTION
    Supports signing rustyfiles.exe, directlook.exe, and the .msi installer using either
    a certificate thumbprint from the Windows Certificate Store or a PFX file, with
    optional timestamping and signature verification.

    Recommended workflow for internal CA signing:
      1. Sign rustyfiles.exe and directlook.exe in BinDir before building the MSI.
      2. Build the MSI via Build-EnterpriseMsi.ps1 -BinDir <BinDir>.
      3. Sign the resulting .msi installer.

.PARAMETER BinDir
    Directory containing rustyfiles.exe and directlook.exe to sign/verify.

.PARAMETER MsiPath
    Path to the RustyFilesEnterprise MSI installer to sign/verify.

.PARAMETER FilePath
    Optional explicit list of file paths to sign/verify.

.PARAMETER Thumbprint
    SHA-1 thumbprint of a code-signing certificate in Cert:\CurrentUser\My or Cert:\LocalMachine\My.

.PARAMETER PfxPath
    Path to a PKCS#12 (.pfx) code-signing certificate file.

.PARAMETER PfxPassword
    SecureString password for -PfxPath. If omitted, the script prompts interactively.

.PARAMETER TimestampUrl
    Optional timestamp authority URL (RFC 3161 when signtool.exe is available, or Authenticode).

.PARAMETER Verify
    Verifies Authenticode signatures on all target files. May be combined with signing or run standalone.
#>
[CmdletBinding()]
param(
    [string]$BinDir,
    [string]$MsiPath,
    [string[]]$FilePath,
    [string]$Thumbprint,
    [string]$PfxPath,
    [SecureString]$PfxPassword,
    [string]$TimestampUrl,
    [switch]$Verify
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

# 1. Resolve target files
$Targets = [System.Collections.Generic.List[string]]::new()

if (-not [string]::IsNullOrWhiteSpace($BinDir)) {
    $ResolvedBin = (Resolve-Path $BinDir).Path
    foreach ($name in @("rustyfiles.exe", "directlook.exe")) {
        $candidate = Join-Path $ResolvedBin $name
        if (-not (Test-Path -Path $candidate -PathType Leaf)) {
            throw "Expected binary not found in BinDir: $candidate"
        }
        $Targets.Add($candidate)
    }
}

if (-not [string]::IsNullOrWhiteSpace($MsiPath)) {
    $Targets.Add((Resolve-Path $MsiPath).Path)
}

if ($FilePath) {
    foreach ($item in $FilePath) {
        $Targets.Add((Resolve-Path $item).Path)
    }
}

if ($Targets.Count -eq 0) {
    throw "No target files specified. Provide -BinDir, -MsiPath, or -FilePath."
}

$DoSign = (-not [string]::IsNullOrWhiteSpace($Thumbprint)) -or (-not [string]::IsNullOrWhiteSpace($PfxPath))
if (-not $DoSign -and -not $Verify) {
    throw "Specify -Thumbprint or -PfxPath to sign, or -Verify to check existing signatures."
}
if ((-not [string]::IsNullOrWhiteSpace($Thumbprint)) -and (-not [string]::IsNullOrWhiteSpace($PfxPath))) {
    throw "Specify either -Thumbprint or -PfxPath, not both."
}

# 2. Sign targets if requested
if ($DoSign) {
    $Cert = $null
    $ResolvedPfx = $null

    if (-not [string]::IsNullOrWhiteSpace($Thumbprint)) {
        $CleanThumb = ($Thumbprint -replace '\s+', '').ToUpperInvariant()
        foreach ($storePath in @("Cert:\CurrentUser\My\$CleanThumb", "Cert:\LocalMachine\My\$CleanThumb")) {
            if (Test-Path -Path $storePath) {
                $Cert = Get-Item -Path $storePath
                break
            }
        }
        if (-not $Cert) {
            throw "Certificate with thumbprint '$CleanThumb' not found in CurrentUser\My or LocalMachine\My."
        }
    } else {
        $ResolvedPfx = (Resolve-Path $PfxPath).Path
        if (-not $PfxPassword) {
            $PfxPassword = Read-Host -Prompt "Enter PFX password" -AsSecureString
        }
        $Cert = [System.Security.Cryptography.X509Certificates.X509Certificate2]::new(
            $ResolvedPfx,
            $PfxPassword,
            [System.Security.Cryptography.X509Certificates.X509KeyStorageFlags]::EphemeralKeySet
        )
    }

    if (-not $Cert.HasPrivateKey) {
        throw "Selected certificate ($($Cert.Subject)) does not have an accessible private key."
    }

    $SignTool = Get-Command signtool.exe -ErrorAction SilentlyContinue

    foreach ($file in $Targets) {
        Write-Host "Signing $file..."
        if ($SignTool -and -not [string]::IsNullOrWhiteSpace($TimestampUrl)) {
            $signArgs = @("sign", "/fd", "SHA256", "/tr", $TimestampUrl, "/td", "SHA256")
            if (-not [string]::IsNullOrWhiteSpace($Thumbprint)) {
                $signArgs += @("/sha1", $Cert.Thumbprint)
                if ($Cert.PSParentPath -match 'LocalMachine') {
                    $signArgs += "/sm"
                }
            } else {
                $PlainPw = [System.Net.NetworkCredential]::new("", $PfxPassword).Password
                $signArgs += @("/f", $ResolvedPfx, "/p", $PlainPw)
            }
            $signArgs += $file
            & $SignTool.Source @signArgs
            if ($LASTEXITCODE -ne 0) {
                throw "signtool.exe failed for $file with exit code $LASTEXITCODE."
            }
        } else {
            $signParams = @{
                FilePath      = $file
                Certificate   = $Cert
                HashAlgorithm = "SHA256"
            }
            if (-not [string]::IsNullOrWhiteSpace($TimestampUrl)) {
                $signParams["TimestampServer"] = $TimestampUrl
            }
            $result = Set-AuthenticodeSignature @signParams
            if ($result.Status -ne "Valid") {
                throw "Signing failed for ${file}: $($result.Status) ($($result.StatusMessage))"
            }
        }
    }
}

# 3. Verify signatures if requested
if ($Verify) {
    $Failures = 0
    foreach ($file in $Targets) {
        $sig = Get-AuthenticodeSignature -FilePath $file
        $subject = if ($sig.SignerCertificate) { $sig.SignerCertificate.Subject } else { "<none>" }
        $thumb = if ($sig.SignerCertificate) { $sig.SignerCertificate.Thumbprint } else { "<none>" }
        $tsa = if ($sig.TimeStamperCertificate) { $sig.TimeStamperCertificate.Subject } else { "<none>" }

        Write-Host "Verify: $file"
        Write-Host "  Status   : $($sig.Status) ($($sig.StatusMessage))"
        Write-Host "  Signer   : $subject [$thumb]"
        Write-Host "  Timestamp: $tsa"

        if ($sig.Status -ne "Valid") {
            $Failures++
        }
    }
    if ($Failures -gt 0) {
        throw "Authenticode verification failed for $Failures file(s)."
    }
}
