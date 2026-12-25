<a id="readme-top"></a>

<div align="center">
  <h1>RustyFiles Enterprise</h1>
  <p><strong>A zero-telemetry, Group Policy-managed Windows file manager for Active Directory and regulated networks.</strong></p>

[![Platform][platform-shield]][enterprise-doc]
[![Network][network-shield]][threat-model-doc]
[![Packaging][packaging-shield]][gpo-doc]
[![License][license-shield]][license-url]

  <p>
    <a href="#enterprise-deployment"><strong>Deployment</strong></a>
    &nbsp;&middot;&nbsp;
    <a href="#active-directory--group-policy-admx--adml"><strong>Group Policy</strong></a>
    &nbsp;&middot;&nbsp;
    <a href="packaging/enterprise/docs/THREAT-MODEL.md"><strong>Threat Model</strong></a>
    &nbsp;&middot;&nbsp;
    <a href="ENTERPRISE.md"><strong>Enterprise Docs</strong></a>
    &nbsp;&middot;&nbsp;
    <a href="https://github.com/joshuadsutcliff/rustyfiles-enterprise/issues/new?template=bug_report.yml"><strong>Report Bug</strong></a>
  </p>
</div>

<details>
  <summary><strong>Table of Contents</strong></summary>
  <ol>
    <li><a href="#what-rustyfiles-enterprise-does">What RustyFiles Enterprise Does</a></li>
    <li><a href="#why-use-rustyfiles-enterprise">Why Use RustyFiles Enterprise</a></li>
    <li><a href="#what-changes-vs-upstream-rustyfiles">What Changes vs. Upstream RustyFiles</a></li>
    <li><a href="#compile-time-zero-network-guarantee">Compile-Time Zero-Network Guarantee</a></li>
    <li><a href="#active-directory--group-policy-admx--adml">Active Directory &amp; Group Policy</a></li>
    <li><a href="#enterprise-deployment">Enterprise Deployment</a></li>
    <li><a href="#core-workstation-capabilities">Core Workstation Capabilities</a></li>
    <li><a href="#building-from-source">Building from Source</a></li>
    <li><a href="#documentation">Documentation</a></li>
    <li><a href="#upstream-attribution--sync-policy">Upstream Attribution &amp; Sync Policy</a></li>
  </ol>
</details>

---

## What RustyFiles Enterprise Does

- **Delivers fast Windows file management:** Provides tabs, dual panes, multithreaded copies, and instant local search.
- **Removes outbound networking at compile time:** Strips update checks, cloud catalogs, and peer-to-peer sharing completely.
- **Manages settings through Group Policy:** Ships Active Directory ADMX templates with computer-over-user enforcement.
- **Deploys cleanly across fleets:** Packages as a silent per-machine MSI for GPO, Intune, or SCCM.
- **Isolates local user data:** Keeps history, caches, and logs out of Active Directory roaming profiles.

### Removed at Compile Time

- Outbound HTTP clients and background auto-updaters
- Peer-to-peer file sharing and SFTP stacks
- Elevated shell helpers and global hook injectors
- Built-in media, email, and archive parsers

## Why Use RustyFiles Enterprise

- **Zero network risk by construction:** CI fails if restricted network crates enter the dependency graph.
- **Built for regulated workplaces:** Supports HIPAA and NIST SP 800-53 workstation controls without runtime switches.
- **Standard Windows security:** Preserves SMB/UNC shares under Kerberos, NTFS permissions, and standard UAC.
- **AppLocker and WDAC ready:** Includes internal Windows CA signing scripts for executables and MSIs.

RustyFiles Enterprise is a hardened Windows fork of [RustyFiles](https://github.com/gelenmedya/rustyfiles) built for IT administrators, Active Directory teams, and security reviewers.

> [!NOTE]
> **Compliance Scope:** RustyFiles Enterprise provides technical controls designed to support regulated environments such as HIPAA and NIST SP 800-53. Deploying a desktop file manager binary alone does not make an organization HIPAA-compliant. Compliance requires full administrative, physical, and technical safeguards managed across the organization. See [Threat Model and Compliance Architecture](packaging/enterprise/docs/THREAT-MODEL.md) for the shared-responsibility matrix.

---

## What Changes vs. Upstream RustyFiles

| Capability | Upstream RustyFiles | RustyFiles Enterprise |
|---|---|---|
| **Target Platform** | Windows (consumer) and macOS | Windows x64 (`x86_64-pc-windows-msvc`) |
| **Installer & Scope** | Per-user Velopack `.exe` with background auto-updater | Per-machine WiX v4 `.msi` (`ALLUSERS=1`) to `%ProgramFiles%\RustyFiles Enterprise\` |
| **Outbound Networking** | GitHub update checks, add-on catalog, weather, Ferry P2P, SFTP | Removed at compile time (`ureq`, `velopack`, `rf-nearby`, `russh`, `tokio` excluded) |
| **Policy Management** | Local user settings only | Active Directory ADMX/ADML (`HKLM` overrides `HKCU`) under `SOFTWARE\Policies\RustyFilesEnterprise` |
| **Profile & Cache Storage** | `%APPDATA%\rustyfiles` (replicates with Roaming Profiles) | `%LOCALAPPDATA%\RustyFilesEnterprise\` (isolated to local workstation) |
| **Default File Manager** | App writes per-user HKCU shell keys | `DisableSelfRegistration=1` by default, IT deploys via User GPP |
| **Elevation & Shell Hooks** | Includes `rf-elevate`, `rf-dialog`, `rf-shellguard` | Excluded at compile time, enforces standard Windows UAC and least privilege |
| **Embedded Parsers** | Built-in video/audio, email, format converter, archive engines | High-risk parsers (`rf-player`, `rustdecoder`, `mail-parser`, `rf-jxl`, `rf-convert`, `rf-archive`) excluded |
| **Code Signing** | Community SignPath releases | Internal AD CS Authenticode workflow (`Sign-InternalCA.ps1`) for AppLocker and WDAC |

---

## Compile-Time Zero-Network Guarantee

Rather than hiding network features behind runtime switches, RustyFiles Enterprise builds with:

```powershell
cargo build --release --locked --no-default-features --features enterprise -p rf-app
```

Every CI build enforces a hard dependency-graph gate with `cargo tree --no-default-features --features enterprise -p rf-app --target x86_64-pc-windows-msvc`. The build fails if any of the 14 restricted crates enter the resolved dependency graph:

- **Networking, Updates, and Lateral Transfer:** `ureq`, `velopack`, `rf-nearby`, `russh`, `tokio`
- **Elevation, COM Injection, and Shell Replacement:** `rf-elevate`, `rf-dialog`, `rf-shellguard`
- **Media, Document, and Archive Parsers:** `rf-player`, `rustdecoder`, `mail-parser`, `rf-jxl`, `rf-convert`, `rf-archive`

SMB and UNC network shares remain available through standard Windows file system APIs (`CreateFile`, `WNet`), governed by Windows Kerberos authentication, SMB signing/encryption, and NTFS permissions.

---

## Active Directory & Group Policy (ADMX / ADML)

RustyFiles Enterprise reads policies from `SOFTWARE\Policies\RustyFilesEnterprise` in `HKLM` first and `HKCU` second. Computer Configuration always takes precedence over User Configuration.

Copy the templates from [`packaging/enterprise/admx/`](packaging/enterprise/admx/) into your Active Directory Central Store:

```text
\\<domain-fqdn>\SYSVOL\<domain-fqdn>\Policies\PolicyDefinitions\RustyFilesEnterprise.admx
\\<domain-fqdn>\SYSVOL\<domain-fqdn>\Policies\PolicyDefinitions\en-US\RustyFilesEnterprise.adml
```

Policies appear in `gpmc.msc` under **Policies > Administrative Templates > RustyFiles Enterprise**:

| Policy | Registry Type | Enterprise Default | Effect When Enabled (`1`) |
|---|---|---|---|
| `DisableSelfRegistration` | `REG_DWORD` | `1` | Blocks app-initiated HKCU shell and startup registry writes |
| `DisableExternalLinks` | `REG_DWORD` | `1` | Suppresses external browser launches from UI links |
| `DisableSystemWideQuickLook` | `REG_DWORD` | `1` | Disables the DirectLook global low-level keyboard hook outside app focus |
| `DisableAdminHelper` | `REG_DWORD` | `1` | Blocks elevated helper process requests |
| `DisablePreviewHandlers` | `REG_DWORD` | `0` | Disables third-party Windows Shell `IPreviewHandler` COM panes |
| `DisableThumbCache` | `REG_DWORD` | `0` | Prevents disk persistence of rendered thumbnails |
| `DisableRemovableMediaPreview` | `REG_DWORD` | `0` | Suppresses previews and thumbnails on removable drives |
| `DisableHistory` | `REG_DWORD` | `0` | Keeps folder navigation history in memory only (no disk write) |
| `DisableLocalLogging` | `REG_DWORD` | `0` | Suppresses local diagnostic and audit log files |
| `AuditLogLevel` | `REG_SZ` | `warn` | Sets audit log verbosity (`off`, `error`, `warn`, `info`) |

---

## Enterprise Deployment

### Per-Machine MSI (GPO, Intune, SCCM)

The WiX v4 MSI installs per-machine (`Scope="perMachine"`, `ALLUSERS=1`) to `%ProgramFiles%\RustyFiles Enterprise\`, creates a Start Menu shortcut, and closes running `rustyfiles.exe` and `directlook.exe` processes cleanly during upgrades without forcing reboots.

- **Silent Install:**
  ```cmd
  msiexec /i "RustyFilesEnterprise-<version>-x64.msi" /qn /norestart
  ```
- **Silent Install with Verbose Log:**
  ```cmd
  msiexec /i "RustyFilesEnterprise-<version>-x64.msi" /qn /norestart /l*v "%TEMP%\RustyFilesEnterprise-install.log"
  ```
- **Silent Uninstall:**
  ```cmd
  msiexec /x "RustyFilesEnterprise-<version>-x64.msi" /qn /norestart
  ```

### Roaming-Profile and PHI Isolation

All local configuration, folder history, thumbnail caches, and diagnostic logs stay in `%LOCALAPPDATA%\RustyFilesEnterprise\` instead of `%APPDATA%`. User file paths and cached previews do not replicate across Active Directory Roaming Profiles or Folder Redirection shares.

### Default File Manager via User GPP

Because `DisableSelfRegistration` defaults to `1`, workstations do not self-register shell overrides. Administrators can bind folder opens and `Win+E` deterministically through User Group Policy Preferences (GPP) Registry items. Full registry keys and Intune Win32 detection rules are documented in [packaging/enterprise/docs/GPO-DEPLOYMENT.md](packaging/enterprise/docs/GPO-DEPLOYMENT.md).

### Internal AD CS Authenticode Signing

For environments enforcing AppLocker or Windows Defender Application Control (WDAC), sign both the compiled executables and the final MSI with your internal AD CS Code Signing certificate:

```powershell
.\packaging\enterprise\scripts\Sign-InternalCA.ps1 -BinDir .\target\release -Thumbprint "<CERT_THUMBPRINT>" -Verify
.\packaging\enterprise\scripts\Build-EnterpriseMsi.ps1 -BinDir .\target\release -OutDir .\dist\enterprise
.\packaging\enterprise\scripts\Sign-InternalCA.ps1 -MsiPath .\dist\enterprise\RustyFilesEnterprise-<version>-x64.msi -Thumbprint "<CERT_THUMBPRINT>" -Verify
```

---

## Core Workstation Capabilities

End users retain the everyday productivity features of RustyFiles without the consumer network surface:

- **Non-blocking browsing:** Folder listings, thumbnails, and copies run off the UI thread so large directories and slow SMB shares do not freeze the window.
- **Tabs and dual panes:** Multi-tab navigation, split dual-pane workflows, pane comparison, and saved layouts.
- **High-speed file operations:** Multithreaded copy engine with conflict resolution, bulk rename, undo/redo, and disk usage analysis.
- **Instant local search:** Indexed local file-name search and quick search.
- **DirectLook preview:** Lightweight file previews on `Space` (with third-party COM preview handlers and removable media previews controllable via GPO).

---

## Building from Source

Build on Windows (`x86_64-pc-windows-msvc`) with Rust stable, Visual Studio C++ Build Tools, and WiX Toolset v4 (`4.0.6`):

```powershell
# 1. Verify the zero-network dependency gate
cargo tree --no-default-features --features enterprise -p rf-app --target x86_64-pc-windows-msvc

# 2. Run enterprise policy unit tests
cargo test --locked -p rf-core enterprise_policy

# 3. Compile hardened binaries
cargo build --release --locked --no-default-features --features enterprise -p rf-app

# 4. Build the WiX v4 MSI and SHA256SUMS.txt
dotnet tool install --global wix --version 4.0.6
wix extension add -g WixToolset.Util.wixext/4.0.6
.\packaging\enterprise\scripts\Build-EnterpriseMsi.ps1 -BinDir .\target\release
```

---

## Documentation

- [ENTERPRISE.md](ENTERPRISE.md) : Architecture overview, build commands, and manual upstream rebase procedure.
- [packaging/enterprise/docs/GPO-DEPLOYMENT.md](packaging/enterprise/docs/GPO-DEPLOYMENT.md) : Active Directory Central Store import, GPO Software Installation, Intune/SCCM packaging, User GPP default file manager keys, and internal CA signing.
- [packaging/enterprise/docs/THREAT-MODEL.md](packaging/enterprise/docs/THREAT-MODEL.md) : Zero-egress compile-time guarantee, excluded crate rationale, local profile isolation, and HIPAA/NIST shared-responsibility matrix.
- [packaging/enterprise/admx/](packaging/enterprise/admx/) : Group Policy Administrative Templates (`RustyFilesEnterprise.admx` and `en-US/RustyFilesEnterprise.adml`).

---

## Upstream Attribution & Sync Policy

RustyFiles Enterprise is an independent enterprise fork of [gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles) by [gelenmedya](https://github.com/gelenmedya), released under the [MIT License](LICENSE).

- The `main` branch mirrors `gelenmedya/rustyfiles:main`.
- The `enterprise` branch layers zero-network feature gates, GPO policy controls, ADMX templates, and WiX v4 MSI packaging on top of upstream releases.
- Automated upstream syncing runs via [`.github/workflows/sync-upstream.yml`](.github/workflows/sync-upstream.yml), preserving all enterprise-owned files (`README.md`, `ENTERPRISE.md`, `packaging/enterprise/**`, and `.github/workflows/**`) and validating every clean merge against the `cargo tree` dependency gate, policy unit tests, and enterprise release build before merging.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- MARKDOWN LINKS & IMAGES -->
[platform-shield]: https://img.shields.io/badge/Windows-x64_Enterprise-0078D4?style=flat-square
[enterprise-doc]: ENTERPRISE.md
[network-shield]: https://img.shields.io/badge/Telemetry-Zero_Egress_(Compile--Time)-107C10?style=flat-square
[threat-model-doc]: packaging/enterprise/docs/THREAT-MODEL.md
[packaging-shield]: https://img.shields.io/badge/Deployment-WiX_v4_MSI_%2B_ADMX-232326?style=flat-square
[gpo-doc]: packaging/enterprise/docs/GPO-DEPLOYMENT.md
[license-shield]: https://img.shields.io/badge/License-MIT-3d3d44?style=flat-square
[license-url]: LICENSE
