# Enterprise Threat Model and Compliance Architecture

RustyFiles Enterprise is a Zero-Telemetry, GPO-Managed Enterprise File Manager for Windows (designed for regulated environments such as HIPAA and NIST). Deploying a desktop file manager binary alone does not make an organization HIPAA-compliant. Compliance depends on administrative, physical, and technical safeguards implemented across the entire organization.

## 1. Zero-Egress Compile-Time Guarantee

Upstream consumer builds include network features such as GitHub auto-updates, add-on catalog fetches, Open-Meteo weather queries, LAN peer-to-peer transfers, and SFTP browsing. Rather than relying solely on runtime configuration toggles, RustyFiles Enterprise removes those capabilities at compile time using:

```bash
cargo build --release --locked --no-default-features --features enterprise -p rf-app
```

CI enforces a hard dependency-graph gate on every build using:

```bash
cargo tree --no-default-features --features enterprise -p rf-app --target x86_64-pc-windows-msvc
```

If any excluded crate appears anywhere in the resolved dependency graph, the build fails before binaries or MSI packages are produced.

## 2. Excluded Crates and Parsers

The following crates are excluded from the Enterprise build graph by design:

| Excluded Crate | Upstream Purpose | Security Rationale for Removal |
|---|---|---|
| `ureq` | HTTP/HTTPS client (update checks, add-ons, weather, speed test links) | Eliminates direct outbound HTTP/HTTPS stack from the file manager |
| `velopack` | Self-updater and delta release downloader | Prevents unapproved binary downloads outside IT patch channels |
| `rf-nearby` | LAN mDNS discovery and QUIC peer-to-peer file sharing | Prevents unmonitored lateral file transfers over local subnets |
| `russh` | SSH/SFTP client | Removes embedded SSH transport and credential handling surface |
| `tokio` | Async network runtime used by peer sharing and SFTP | Removes general-purpose async network runtime from the dependency graph |
| `rf-dialog` | In-process COM Open/Save dialog DLL loaded into third-party apps | Prevents DLL injection into external processes and reduces stability risk |
| `rf-shellguard` | Winlogon shell replacement watchdog | Removes experimental Explorer shell replacement attack surface |
| `rf-elevate` | Out-of-process administrator elevation helper | Enforces least privilege; admin operations use standard Windows UAC/IT tooling |
| `rf-player` | Embedded audio/video player pipeline | Reduces complex media container/codec parser exposure on untrusted files |
| `rustdecoder` | Hardware/software video bitstream decoder | Reduces native decoder memory and parsing attack surface |
| `mail-parser` | `.eml` email message parser | Eliminates MIME/header parser exposure to untrusted email attachments |
| `rf-jxl` | Custom JPEG XL encoder for thumbnail caches | Eliminates unnecessary codec encoder complexity |
| `rf-convert` | Multi-format document, spreadsheet, and media converter | Eliminates built-in format conversion parsers (`calamine`, `markdown`, etc.) |
| `rf-archive` | Built-in archive extraction and virtual folder parsing | Reduces archive parser exposure to malformed compressed payloads |

In addition to compile-time crate removal, GPO controls allow administrators to set `DisablePreviewHandlers = 1` to block third-party Windows Shell `IPreviewHandler` COM extensions and `DisableRemovableMediaPreview = 1` to suppress automatic previews on USB and optical media.

## 3. Local Profile and PHI Isolation

Consumer builds store user settings and tags in `%APPDATA%\rustyfiles` (roaming profile) and caches/history in `%LOCALAPPDATA%\rustyfiles`. In Active Directory environments using Roaming Profiles or Folder Redirection, storing file paths, thumbnails, or diagnostic logs under `%APPDATA%` replicates that metadata to network file servers and across every workstation a user signs into.

RustyFiles Enterprise isolates local application state under `%LOCALAPPDATA%\RustyFilesEnterprise\`:

- **No roaming profile replication**: Folder history, thumbnail caches, and local diagnostic logs stay bound to the local workstation profile under `%LOCALAPPDATA%\RustyFilesEnterprise\`.
- **Policy-controlled persistence**:
  - `DisableHistory = 1` keeps visited folder paths in memory only, preventing path names (which may encode client or patient names) from hitting disk.
  - `DisableThumbCache = 1` prevents rendered document and image thumbnails from being written to disk.
  - `DisableLocalLogging = 1` suppresses local log files when ephemeral workstation operation is required.
  - `DisableRemovableMediaPreview = 1` avoids automatic parsing or thumbnail caching of files on portable drives.

## 4. Network Boundary Residual Behavior

While the application binary contains zero telemetry and zero outbound HTTP, SSH, or peer-to-peer libraries, the host Windows operating system still mediates:

- **SMB / UNC shares** opened by the user through Windows file system APIs (`CreateFile`, `WNet`), governed by Windows SMB signing/encryption, Kerberos, and NTFS permissions.
- **External links**, which are suppressed when `DisableExternalLinks = 1` (the Enterprise default). When explicitly enabled (`0`) by policy, clicking a link delegates the URL to the system default browser via Windows Shell.

## 5. HIPAA and NIST Shared-Responsibility Matrix

| Control Domain | Reference Controls | RustyFiles Enterprise Responsibility | Customer / IT Organization Responsibility |
|---|---|---|---|
| **Transmission Security and Zero Egress** | HIPAA 164.312(e)(1), NIST SP 800-53 SC-7 | Excludes HTTP, auto-update, peer transfer, and SFTP crates at compile time; suppresses external links by default | Enforce Windows Firewall rules, SMB signing/encryption, and network segmentation |
| **Access Control and Least Privilege** | HIPAA 164.312(a)(1), NIST SP 800-53 AC-6 | Excludes `rf-elevate` and disables self-registration by default (`DisableSelfRegistration = 1`) | Manage standard user privileges, NTFS ACLs, and GPO/GPP enforcement |
| **Audit Controls** | HIPAA 164.312(b), NIST SP 800-53 AU-2 / AU-3 | Supports GPO-managed `AuditLogLevel` (`off`, `error`, `warn`, `info`) and local log toggle | Configure desired audit level via ADMX, protect log storage, and collect/forward logs as required |
| **Integrity and Software Supply Chain** | HIPAA 164.312(c)(1), NIST SP 800-53 SI-7 | Provides deterministic `--locked` builds, `cargo tree` gate, `SHA256SUMS.txt`, and `Sign-InternalCA.ps1` | Sign binaries and MSI with internal AD CS CA, enforce AppLocker/WDAC, and verify hashes |
| **Workstation and Media Security** | HIPAA 164.310(b)/(c), NIST SP 800-53 MP-7 | Isolates data under `%LOCALAPPDATA%\RustyFilesEnterprise\`; supports disabling removable media previews and disk caches | Enable BitLocker full-disk encryption, screen lock timeouts, and USB device control policies |
| **Administrative Safeguards** | HIPAA 164.308 | Provides verifiable build provenance and documented threat model | Maintain risk assessments, workforce training, incident response, and BAAs where applicable |

RustyFiles Enterprise provides technical controls that support an organization's compliance posture, but a desktop file manager binary alone does not make an organization HIPAA-compliant.
