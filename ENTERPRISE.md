# RustyFiles Enterprise

RustyFiles Enterprise is a Zero-Telemetry, GPO-Managed Enterprise File Manager for Windows (designed for regulated environments such as HIPAA and NIST). It compiles `rf-app` without outbound networking, auto-updaters, peer-to-peer sharing, or high-risk media/archive parsers, and adds Windows Group Policy (`HKLM` / `HKCU`) controls with WiX v4 MSI packaging.

Deploying a desktop file manager binary alone does not make an organization HIPAA-compliant. Compliance requires full administrative, physical, and technical safeguards managed by the organization.

## Architecture Overview

- **Compile-time feature isolation**: Built with `--no-default-features --features enterprise`, excluding `ureq`, `velopack`, `rf-nearby`, `russh`, `tokio`, `rf-dialog`, `rf-shellguard`, `rf-elevate`, `rf-player`, `rustdecoder`, `mail-parser`, `rf-jxl`, `rf-convert`, and `rf-archive`.
- **Installed footprint**: Per-machine MSI (`Scope="perMachine"`, `ALLUSERS=1`) installs `rustyfiles.exe` and `directlook.exe` to `%ProgramFiles%\RustyFiles Enterprise\`.
- **Roaming-profile isolation**: Local configuration, history, thumbnail caches, and diagnostic logs use `%LOCALAPPDATA%\RustyFilesEnterprise\` instead of `%APPDATA%`, preventing user file metadata from replicating across roaming profiles.
- **Policy precedence**: Reads `SOFTWARE\Policies\RustyFilesEnterprise` from `HKLM` first and `HKCU` second. Computer policy always overrides User policy.

### Group Policy Controls (ADMX)

| Policy | Type | Enterprise Default | Purpose |
|---|---|---|---|
| `DisableSelfRegistration` | `REG_DWORD` | `1` | Blocks app-initiated HKCU shell and startup registry writes |
| `DisableExternalLinks` | `REG_DWORD` | `1` | Suppresses external browser launches from UI links |
| `DisableSystemWideQuickLook` | `REG_DWORD` | `1` | Disables DirectLook global keyboard hook outside app focus |
| `DisableAdminHelper` | `REG_DWORD` | `1` | Blocks elevated helper process requests |
| `DisablePreviewHandlers` | `REG_DWORD` | `0` | Disables third-party Windows Shell `IPreviewHandler` COM previews |
| `DisableThumbCache` | `REG_DWORD` | `0` | Disables disk persistence of rendered thumbnails |
| `DisableRemovableMediaPreview` | `REG_DWORD` | `0` | Suppresses previews and thumbnails on removable drives |
| `DisableHistory` | `REG_DWORD` | `0` | Disables writing folder navigation history to disk |
| `DisableLocalLogging` | `REG_DWORD` | `0` | Disables writing local diagnostic and audit log files |
| `AuditLogLevel` | `REG_SZ` | `warn` | Sets audit log verbosity (`off`, `error`, `warn`, `info`) |

See [packaging/enterprise/docs/GPO-DEPLOYMENT.md](packaging/enterprise/docs/GPO-DEPLOYMENT.md) for Active Directory, Intune, SCCM, and User GPP setup, and [packaging/enterprise/docs/THREAT-MODEL.md](packaging/enterprise/docs/THREAT-MODEL.md) for the security architecture.

## Build Commands

Run all builds on Windows (`x86_64-pc-windows-msvc`) with Rust stable and WiX Toolset v4 (`4.0.6`).

1. **Verify the dependency exclusion gate**:
   ```powershell
   cargo tree --no-default-features --features enterprise -p rf-app --target x86_64-pc-windows-msvc
   ```
2. **Run enterprise policy unit tests**:
   ```powershell
   cargo test --locked -p rf-core enterprise_policy
   ```
3. **Compile the hardened Enterprise binaries**:
   ```powershell
   cargo build --release --locked --no-default-features --features enterprise -p rf-app
   ```
4. **Build the WiX v4 MSI and `SHA256SUMS.txt`**:
   ```powershell
   dotnet tool install --global wix --version 4.0.6
   wix extension add -g WixToolset.Util.wixext/4.0.6
   .\packaging\enterprise\scripts\Build-EnterpriseMsi.ps1 -BinDir .\target\release
   ```
5. **Sign with an internal AD CS certificate (optional)**:
   ```powershell
   .\packaging\enterprise\scripts\Sign-InternalCA.ps1 `
     -BinDir .\target\release `
     -Thumbprint "<CERT_THUMBPRINT>" `
     -Verify
   .\packaging\enterprise\scripts\Build-EnterpriseMsi.ps1 -BinDir .\target\release
   .\packaging\enterprise\scripts\Sign-InternalCA.ps1 `
     -MsiPath .\dist\enterprise\RustyFilesEnterprise-1.2.2-x64.msi `
     -Thumbprint "<CERT_THUMBPRINT>" `
     -Verify
   ```

## Upstream Rebase Workflow

Keep enterprise hardening layered cleanly on top of upstream releases without mixing unrelated diffs:

1. Ensure the `upstream` remote points to `https://github.com/gelenmedya/rustyfiles.git`:
   ```bash
   git remote add upstream https://github.com/gelenmedya/rustyfiles.git
   ```
2. Fetch upstream tags:
   ```bash
   git fetch upstream --tags
   ```
3. Create a new release branch from the current enterprise branch and rebase onto the target upstream tag (for example `v1.2.3`):
   ```bash
   git checkout -b enterprise/v1.2.3
   git rebase --onto v1.2.3 v1.2.2 enterprise/v1.2.3
   ```
4. Resolve any feature-gate conflicts in `crates/` while preserving `--no-default-features --features enterprise` isolation and keeping `README.md` changes limited to the top Enterprise callout.
5. Run the verification checklist below, then tag `enterprise-v1.2.3` to trigger `.github/workflows/release-enterprise.yml`.

## Verification Checklist

- [ ] `cargo tree --no-default-features --features enterprise -p rf-app --target x86_64-pc-windows-msvc` contains zero excluded crates (`rf-nearby`, `velopack`, `ureq`, `rf-dialog`, `rf-shellguard`, `rf-elevate`, `rf-player`, `rustdecoder`, `mail-parser`, `rf-jxl`, `rf-convert`, `rf-archive`, `russh`, `tokio`).
- [ ] `cargo test --locked -p rf-core enterprise_policy` passes.
- [ ] `cargo build --release --locked --no-default-features --features enterprise -p rf-app` succeeds cleanly.
- [ ] XML validation passes for `packaging/enterprise/wix/*.wxs`, `packaging/enterprise/admx/RustyFilesEnterprise.admx`, and `packaging/enterprise/admx/en-US/RustyFilesEnterprise.adml`.
- [ ] `Build-EnterpriseMsi.ps1` produces `RustyFilesEnterprise-<version>-x64.msi` and `SHA256SUMS.txt`.
- [ ] Silent MSI install (`msiexec /i RustyFilesEnterprise-<version>-x64.msi /qn`), major upgrade over prior version, and silent uninstall (`msiexec /x ... /qn`) succeed without reboot prompts while `rustyfiles.exe` or `directlook.exe` is open.
- [ ] ADMX/ADML templates load cleanly in `gpmc.msc` with all 10 policies under `Administrative Templates > RustyFiles Enterprise`.
- [ ] `Sign-InternalCA.ps1 -Verify` reports `Status: Valid` on signed executables and MSI.
