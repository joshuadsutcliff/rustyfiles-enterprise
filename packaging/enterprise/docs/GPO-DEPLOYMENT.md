# Group Policy and Endpoint Deployment Guide

RustyFiles Enterprise is a Zero-Telemetry, GPO-Managed Enterprise File Manager for Windows (designed for regulated environments such as HIPAA and NIST). Deploying a desktop file manager binary alone does not make an organization HIPAA-compliant. Compliance requires organizational administrative, physical, and technical safeguards configured across the full environment.

This guide covers Active Directory ADMX Central Store import, MSI deployment through Group Policy, Intune, or SCCM, User Group Policy Preferences (GPP) for default file manager enforcement, and internal CA Authenticode signing.

## 1. Import ADMX and ADML Templates to the Central Store

The policy definitions in `packaging/enterprise/admx/` manage registry values under `SOFTWARE\Policies\RustyFilesEnterprise`. Policies apply to both Computer Configuration (`HKLM`) and User Configuration (`HKCU`). Computer Configuration takes precedence over User Configuration when both are defined.

1. Locate your Active Directory Central Store on a domain controller or management host:
   ```text
   \\<domain-fqdn>\SYSVOL\<domain-fqdn>\Policies\PolicyDefinitions\
   ```
   Create the `PolicyDefinitions` and `PolicyDefinitions\en-US` directories if your domain does not yet use a Central Store.
2. Copy `packaging/enterprise/admx/RustyFilesEnterprise.admx` into:
   ```text
   \\<domain-fqdn>\SYSVOL\<domain-fqdn>\Policies\PolicyDefinitions\RustyFilesEnterprise.admx
   ```
3. Copy `packaging/enterprise/admx/en-US/RustyFilesEnterprise.adml` into:
   ```text
   \\<domain-fqdn>\SYSVOL\<domain-fqdn>\Policies\PolicyDefinitions\en-US\RustyFilesEnterprise.adml
   ```
4. Open `gpmc.msc`, edit a target GPO, and confirm that the following nodes appear under both **Computer Configuration** and **User Configuration**:
   `Policies > Administrative Templates > RustyFiles Enterprise`
   - **System Integration and Privileges**: `DisableSelfRegistration`, `DisableExternalLinks`, `DisableSystemWideQuickLook`, `DisableAdminHelper`
   - **Content Preview and Caching**: `DisablePreviewHandlers`, `DisableThumbCache`, `DisableRemovableMediaPreview`
   - **History and Audit Logging**: `DisableHistory`, `DisableLocalLogging`, `AuditLogLevel`

### Policy Defaults When Not Configured

| Policy Name | Registry Type | Enterprise Default | Effect When Enabled (`1`) |
|---|---|---|---|
| `DisableSelfRegistration` | `REG_DWORD` | `1` | Blocks app-initiated HKCU registry and startup edits |
| `DisableExternalLinks` | `REG_DWORD` | `1` | Suppresses external browser launches from UI links |
| `DisableSystemWideQuickLook` | `REG_DWORD` | `1` | Blocks DirectLook global low-level keyboard hook |
| `DisableAdminHelper` | `REG_DWORD` | `1` | Blocks elevated helper invocation |
| `DisablePreviewHandlers` | `REG_DWORD` | `0` | Disables third-party Windows Shell `IPreviewHandler` COM panes |
| `DisableThumbCache` | `REG_DWORD` | `0` | Prevents disk persistence of rendered thumbnails |
| `DisableRemovableMediaPreview` | `REG_DWORD` | `0` | Suppresses preview and thumbnail generation on removable drives |
| `DisableHistory` | `REG_DWORD` | `0` | Prevents folder navigation history from writing to disk |
| `DisableLocalLogging` | `REG_DWORD` | `0` | Suppresses local diagnostic and audit log files |
| `AuditLogLevel` | `REG_SZ` | `warn` | Sets verbosity (`off`, `error`, `warn`, `info`) |

## 2. Deploy the MSI via Active Directory Group Policy

The MSI installs per-machine (`Scope="perMachine"`, `ALLUSERS=1`) to `%ProgramFiles%\RustyFiles Enterprise\`, creates a Start Menu shortcut, and closes running `rustyfiles.exe` and `directlook.exe` processes during upgrades without triggering `FilesInUse` reboot prompts.

1. Place `RustyFilesEnterprise-<version>-x64.msi` on a DFS or file share accessible for reading by `Domain Computers` (for example `\\<fileserver>\Software$\RustyFilesEnterprise\`).
2. Create or edit a GPO linked to the target computer OU.
3. Navigate to **Computer Configuration > Policies > Software Settings > Software installation**.
4. Right-click **Software installation**, select **New > Package**, and browse to the UNC path of the MSI.
5. Select **Assigned** and confirm.
6. During upgrades, add the new version MSI to the same node and verify on the **Upgrades** tab that it automatically upgrades the prior RustyFiles Enterprise package.

## 3. Deploy via Microsoft Intune (Win32) or SCCM

### Silent Install and Uninstall Commands

- **Silent Install**:
  ```cmd
  msiexec /i "RustyFilesEnterprise-<version>-x64.msi" /qn /norestart
  ```
- **Silent Install with MSI Log**:
  ```cmd
  msiexec /i "RustyFilesEnterprise-<version>-x64.msi" /qn /norestart /l*v "%TEMP%\RustyFilesEnterprise-install.log"
  ```
- **Silent Uninstall (by MSI file or ProductCode)**:
  ```cmd
  msiexec /x "RustyFilesEnterprise-<version>-x64.msi" /qn /norestart
  ```

### Intune Win32 Packaging and Detection

1. Package the `.msi` with `IntuneWinAppUtil.exe` (`-s RustyFilesEnterprise-<version>-x64.msi`).
2. Set install behavior to **System**.
3. Configure the detection rule using either:
   - **MSI Product Code** (auto-populated from the `.msi` by Intune) with version check `>= <version>`, or
   - **File existence**: Path `%ProgramFiles%\RustyFiles Enterprise`, File `rustyfiles.exe`, version greater than or equal to `<version>`.
4. For ADMX policy management in Intune, upload `RustyFilesEnterprise.admx` and `en-US\RustyFilesEnterprise.adml` via **Devices > Configuration > Import ADMX**.

## 4. Enforce Default File Manager via User GPP

Because `DisableSelfRegistration` defaults to `1` in Enterprise builds, `rustyfiles.exe` will not write per-user shell overrides on its own. Administrators can bind folder openings and `Win+E` consistently using User Group Policy Preferences (GPP) Registry items.

Configure these items under **User Configuration > Preferences > Windows Settings > Registry** with Action set to **Update** (or **Replace**):

1. **Folder Open Command**:
   - Hive: `HKEY_CURRENT_USER`
   - Key Path: `Software\Classes\Folder\shell\open\command`
   - Value Name: `(Default)`
   - Value Type: `REG_SZ`
   - Value Data: `"C:\Program Files\RustyFiles Enterprise\rustyfiles.exe" "%1"`
2. **Folder Open DelegateExecute Clear**:
   - Hive: `HKEY_CURRENT_USER`
   - Key Path: `Software\Classes\Folder\shell\open\command`
   - Value Name: `DelegateExecute`
   - Value Type: `REG_SZ`
   - Value Data: `` (empty string)
3. **Folder Explore Command** (optional, mirrors Open):
   - Hive: `HKEY_CURRENT_USER`
   - Key Path: `Software\Classes\Folder\shell\explore\command`
   - Value Name: `(Default)`
   - Value Type: `REG_SZ`
   - Value Data: `"C:\Program Files\RustyFiles Enterprise\rustyfiles.exe" "%1"`
   - Also set `DelegateExecute` (`REG_SZ`) to `` (empty string) under the same key.
4. **Win+E Shortcut CLSID Override**:
   - Hive: `HKEY_CURRENT_USER`
   - Key Path: `Software\Classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}\shell\opennewwindow\command`
   - Value Name: `(Default)`
   - Value Type: `REG_SZ`
   - Value Data: `"C:\Program Files\RustyFiles Enterprise\rustyfiles.exe"`
5. **Win+E DelegateExecute Clear**:
   - Hive: `HKEY_CURRENT_USER`
   - Key Path: `Software\Classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}\shell\opennewwindow\command`
   - Value Name: `DelegateExecute`
   - Value Type: `REG_SZ`
   - Value Data: `` (empty string)

To revert workstations to Windows Explorer, switch the GPP Action on those keys to **Delete** (`Software\Classes\Folder\shell\open`, `Software\Classes\Folder\shell\explore`, and `Software\Classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}`).

## 5. Internal CA Authenticode Signing

Organizations running AppLocker, Windows Defender Application Control (WDAC), or internal trust baselines should sign the executables before packing the MSI, then sign the MSI itself using an AD CS Code Signing certificate.

1. Issue a Code Signing certificate from your internal AD CS template to the build or release operator.
2. Deploy the issuing CA root/intermediate certificate and the signing certificate (if required by WDAC or Trusted Publishers policy) via GPO under **Computer Configuration > Policies > Windows Settings > Security Settings > Public Key Policies**.
3. Sign the compiled executables, rebuild the MSI so it embeds the signed executables, and sign the MSI:

```powershell
# 1. Sign binaries in target\release
.\packaging\enterprise\scripts\Sign-InternalCA.ps1 `
  -BinDir .\target\release `
  -Thumbprint "<CERT_THUMBPRINT>" `
  -TimestampUrl "http://timestamp.digicert.com" `
  -Verify

# 2. Build MSI containing the signed binaries
.\packaging\enterprise\scripts\Build-EnterpriseMsi.ps1 `
  -BinDir .\target\release `
  -OutDir .\dist\enterprise

# 3. Sign and verify the MSI
.\packaging\enterprise\scripts\Sign-InternalCA.ps1 `
  -MsiPath .\dist\enterprise\RustyFilesEnterprise-1.2.2-x64.msi `
  -Thumbprint "<CERT_THUMBPRINT>" `
  -TimestampUrl "http://timestamp.digicert.com" `
  -Verify
```

For disconnected environments without external RFC 3161 TSA access, omit `-TimestampUrl` or point it to an internal TSA endpoint.
