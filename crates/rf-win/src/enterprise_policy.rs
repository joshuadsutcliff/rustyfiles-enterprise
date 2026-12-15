//! Windows Group Policy loader for `HKLM\Software\Policies\RustyFilesEnterprise`
//! with `HKCU\Software\Policies\RustyFilesEnterprise` fallback (`HKLM` always wins).

use std::sync::OnceLock;

pub use rf_core::enterprise_policy::{
    AuditLogLevel, EffectiveSettings, EnterprisePolicy, PolicyLayer, PolicyOverlay, REGISTRY_SUBKEY, is_external_url,
};

static ACTIVE: OnceLock<EnterprisePolicy> = OnceLock::new();

#[cfg(feature = "policy")]
fn read_layer(hive: &windows_registry::Key) -> PolicyLayer {
    let Ok(key) = hive.open(REGISTRY_SUBKEY) else {
        return PolicyLayer::default();
    };
    PolicyLayer {
        disable_self_registration: key.get_u32("DisableSelfRegistration").ok(),
        disable_external_links: key.get_u32("DisableExternalLinks").ok(),
        disable_system_wide_quick_look: key.get_u32("DisableSystemWideQuickLook").ok(),
        disable_preview_handlers: key.get_u32("DisablePreviewHandlers").ok(),
        disable_thumb_cache: key.get_u32("DisableThumbCache").ok(),
        disable_history: key.get_u32("DisableHistory").ok(),
        disable_local_logging: key.get_u32("DisableLocalLogging").ok(),
        audit_log_level: key.get_string("AuditLogLevel").ok(),
        disable_removable_media_preview: key.get_u32("DisableRemovableMediaPreview").ok(),
        disable_admin_helper: key.get_u32("DisableAdminHelper").ok(),
    }
}

/// Reads the current Group Policy state from the Windows registry (`HKLM` > `HKCU` > enterprise defaults)
/// when the `policy` feature is enabled, or returns permissive defaults in upstream builds.
pub fn load() -> EnterprisePolicy {
    #[cfg(feature = "policy")]
    {
        let hklm = read_layer(windows_registry::LOCAL_MACHINE);
        let hkcu = read_layer(windows_registry::CURRENT_USER);
        EnterprisePolicy::resolve(EnterprisePolicy::enterprise_defaults(), &hklm, &hkcu)
    }
    #[cfg(not(feature = "policy"))]
    {
        EnterprisePolicy::permissive()
    }
}

/// Loads and latches the active policy for this process. Safe to call multiple times.
pub fn init() -> EnterprisePolicy {
    *ACTIVE.get_or_init(load)
}

/// Returns the active [`EnterprisePolicy`] for this process, loading it on first access if needed.
pub fn active() -> EnterprisePolicy {
    *ACTIVE.get_or_init(load)
}
