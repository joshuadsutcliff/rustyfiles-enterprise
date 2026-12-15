//! Enterprise Group Policy model, precedence resolution, and read-only settings overlay.
//!
//! Pure, platform-independent logic lives here so it can be unit-tested on any host.
//! The Windows registry loader (`HKLM` / `HKCU`) lives in `rf-win::enterprise_policy`.

/// Registry subkey under `HKLM` and `HKCU` for enterprise policy values.
pub const REGISTRY_SUBKEY: &str = r"Software\Policies\RustyFilesEnterprise";

/// Allowed values for the `AuditLogLevel` policy (`REG_SZ`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditLogLevel {
    Off,
    Error,
    Warn,
    Info,
}

impl AuditLogLevel {
    /// Parses a `REG_SZ` audit log level value (`"off"`, `"error"`, `"warn"`, `"info"`).
    /// Returns `None` for unrecognized or empty strings so callers can fall back cleanly.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "off" => Some(Self::Off),
            "error" => Some(Self::Error),
            "warn" => Some(Self::Warn),
            "info" => Some(Self::Info),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
        }
    }
}

/// Unmerged policy values read from a single configuration hive (`HKLM` or `HKCU`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PolicyLayer {
    pub disable_self_registration: Option<u32>,
    pub disable_external_links: Option<u32>,
    pub disable_system_wide_quick_look: Option<u32>,
    pub disable_preview_handlers: Option<u32>,
    pub disable_thumb_cache: Option<u32>,
    pub disable_history: Option<u32>,
    pub disable_local_logging: Option<u32>,
    pub audit_log_level: Option<String>,
    pub disable_removable_media_preview: Option<u32>,
    pub disable_admin_helper: Option<u32>,
}

/// Resolved enterprise policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnterprisePolicy {
    pub disable_self_registration: bool,
    pub disable_external_links: bool,
    pub disable_system_wide_quick_look: bool,
    pub disable_preview_handlers: bool,
    pub disable_thumb_cache: bool,
    pub disable_history: bool,
    pub disable_local_logging: bool,
    pub audit_log_level: AuditLogLevel,
    pub disable_removable_media_preview: bool,
    pub disable_admin_helper: bool,
}

impl EnterprisePolicy {
    /// Secure enterprise defaults applied when the `enterprise` / `policy` feature is enabled
    /// and neither `HKLM` nor `HKCU` overrides a key.
    pub const fn enterprise_defaults() -> Self {
        Self {
            disable_self_registration: true,
            disable_external_links: true,
            disable_system_wide_quick_look: true,
            disable_preview_handlers: false,
            disable_thumb_cache: false,
            disable_history: false,
            disable_local_logging: false,
            audit_log_level: AuditLogLevel::Warn,
            disable_removable_media_preview: false,
            disable_admin_helper: true,
        }
    }

    /// Permissive baseline used when enterprise policy enforcement is not enabled.
    pub const fn permissive() -> Self {
        Self {
            disable_self_registration: false,
            disable_external_links: false,
            disable_system_wide_quick_look: false,
            disable_preview_handlers: false,
            disable_thumb_cache: false,
            disable_history: false,
            disable_local_logging: false,
            audit_log_level: AuditLogLevel::Warn,
            disable_removable_media_preview: false,
            disable_admin_helper: false,
        }
    }

    /// Resolves effective policy with strict precedence: `HKLM` > `HKCU` > `base`.
    /// Any `REG_DWORD` value != 0 enables the restriction; `0` explicitly clears it.
    pub fn resolve(base: Self, hklm: &PolicyLayer, hkcu: &PolicyLayer) -> Self {
        let pick_bool = |m: Option<u32>, u: Option<u32>, d: bool| -> bool {
            m.map(|v| v != 0).or_else(|| u.map(|v| v != 0)).unwrap_or(d)
        };

        let audit_log_level = hklm
            .audit_log_level
            .as_deref()
            .and_then(AuditLogLevel::parse)
            .or_else(|| hkcu.audit_log_level.as_deref().and_then(AuditLogLevel::parse))
            .unwrap_or(base.audit_log_level);

        Self {
            disable_self_registration: pick_bool(hklm.disable_self_registration, hkcu.disable_self_registration, base.disable_self_registration),
            disable_external_links: pick_bool(hklm.disable_external_links, hkcu.disable_external_links, base.disable_external_links),
            disable_system_wide_quick_look: pick_bool(hklm.disable_system_wide_quick_look, hkcu.disable_system_wide_quick_look, base.disable_system_wide_quick_look),
            disable_preview_handlers: pick_bool(hklm.disable_preview_handlers, hkcu.disable_preview_handlers, base.disable_preview_handlers),
            disable_thumb_cache: pick_bool(hklm.disable_thumb_cache, hkcu.disable_thumb_cache, base.disable_thumb_cache),
            disable_history: pick_bool(hklm.disable_history, hkcu.disable_history, base.disable_history),
            disable_local_logging: pick_bool(hklm.disable_local_logging, hkcu.disable_local_logging, base.disable_local_logging),
            audit_log_level,
            disable_removable_media_preview: pick_bool(hklm.disable_removable_media_preview, hkcu.disable_removable_media_preview, base.disable_removable_media_preview),
            disable_admin_helper: pick_bool(hklm.disable_admin_helper, hkcu.disable_admin_helper, base.disable_admin_helper),
        }
    }

    pub const fn self_registration_enabled(&self) -> bool {
        !self.disable_self_registration
    }

    pub const fn external_links_enabled(&self) -> bool {
        !self.disable_external_links
    }

    pub const fn system_wide_quick_look_enabled(&self, user_setting: bool) -> bool {
        !self.disable_system_wide_quick_look && user_setting
    }

    pub const fn preview_handlers_enabled(&self) -> bool {
        !self.disable_preview_handlers
    }

    pub const fn thumb_disk_cache_enabled(&self, user_setting: bool) -> bool {
        !self.disable_thumb_cache && user_setting
    }

    pub fn thumb_cache_budget_bytes(&self, user_thumb_cache_mb: Option<u32>) -> usize {
        if self.disable_thumb_cache {
            0
        } else {
            crate::thumbcache::budget_bytes(user_thumb_cache_mb)
        }
    }

    pub const fn history_enabled(&self, user_setting: bool) -> bool {
        !self.disable_history && user_setting
    }

    pub const fn local_logging_enabled(&self) -> bool {
        !self.disable_local_logging && !matches!(self.audit_log_level, AuditLogLevel::Off)
    }

    pub const fn removable_media_preview_enabled(&self) -> bool {
        !self.disable_removable_media_preview
    }

    pub const fn admin_helper_enabled(&self) -> bool {
        !self.disable_admin_helper
    }
}

/// Read-only view combining a user's persisted preferences with an [`EnterprisePolicy`].
/// Never mutates the underlying user preferences so `Settings::save()` will not persist
/// locked policy values into user TOML.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolicyOverlay {
    pub thumb_disk_cache: bool,
    pub thumb_cache_mb: Option<u32>,
    pub palette_folder_history: bool,
    pub quick_search_recent: bool,
    pub recent_arrivals: bool,
    pub look_system_wide: bool,
}

impl PolicyOverlay {
    pub const fn apply(&self, policy: &EnterprisePolicy) -> EffectiveSettings {
        EffectiveSettings {
            thumb_disk_cache: policy.thumb_disk_cache_enabled(self.thumb_disk_cache),
            thumb_cache_disabled: policy.disable_thumb_cache,
            thumb_cache_mb: if policy.disable_thumb_cache { Some(0) } else { self.thumb_cache_mb },
            palette_folder_history: policy.history_enabled(self.palette_folder_history),
            quick_search_recent: policy.history_enabled(self.quick_search_recent),
            recent_arrivals: policy.history_enabled(self.recent_arrivals),
            look_system_wide: policy.system_wide_quick_look_enabled(self.look_system_wide),
            preview_handlers: policy.preview_handlers_enabled(),
            removable_media_preview: policy.removable_media_preview_enabled(),
            self_registration: policy.self_registration_enabled(),
            external_links: policy.external_links_enabled(),
            local_logging: policy.local_logging_enabled(),
            audit_log_level: policy.audit_log_level,
            admin_helper: policy.admin_helper_enabled(),
        }
    }
}

/// Effective runtime permissions computed from user settings + [`EnterprisePolicy`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectiveSettings {
    pub thumb_disk_cache: bool,
    pub thumb_cache_disabled: bool,
    pub thumb_cache_mb: Option<u32>,
    pub palette_folder_history: bool,
    pub quick_search_recent: bool,
    pub recent_arrivals: bool,
    pub look_system_wide: bool,
    pub preview_handlers: bool,
    pub removable_media_preview: bool,
    pub self_registration: bool,
    pub external_links: bool,
    pub local_logging: bool,
    pub audit_log_level: AuditLogLevel,
    pub admin_helper: bool,
}

/// Returns `true` when `target` is an external URL or store/app link that `DisableExternalLinks`
/// must block. Local file paths, UNC shares, relative paths, shell namespaces, and allowlisted local
/// schemes (`file:`, `shell:`) return `false`.
pub fn is_external_url(target: &str) -> bool {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.as_bytes().get(..4).is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"www.")) {
        return true;
    }
    if let Some((scheme, _)) = trimmed.split_once(':') {
        let is_uri_scheme = scheme.len() >= 2
            && scheme
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'));
        if is_uri_scheme {
            return !(scheme.eq_ignore_ascii_case("file") || scheme.eq_ignore_ascii_case("shell"));
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enterprise_defaults_match_specification() {
        let p = EnterprisePolicy::resolve(
            EnterprisePolicy::enterprise_defaults(),
            &PolicyLayer::default(),
            &PolicyLayer::default(),
        );
        assert!(p.disable_self_registration);
        assert!(p.disable_external_links);
        assert!(p.disable_system_wide_quick_look);
        assert!(!p.disable_preview_handlers);
        assert!(!p.disable_thumb_cache);
        assert!(!p.disable_history);
        assert!(!p.disable_local_logging);
        assert_eq!(p.audit_log_level, AuditLogLevel::Warn);
        assert!(!p.disable_removable_media_preview);
        assert!(p.disable_admin_helper);
    }

    #[test]
    fn hklm_always_beats_hkcu_even_when_clearing_flag() {
        let hklm = PolicyLayer {
            disable_self_registration: Some(0),
            disable_preview_handlers: Some(1),
            audit_log_level: Some("error".into()),
            ..Default::default()
        };
        let hkcu = PolicyLayer {
            disable_self_registration: Some(1),
            disable_preview_handlers: Some(0),
            disable_history: Some(1),
            audit_log_level: Some("info".into()),
            ..Default::default()
        };
        let p = EnterprisePolicy::resolve(EnterprisePolicy::enterprise_defaults(), &hklm, &hkcu);
        assert!(!p.disable_self_registration, "HKLM 0 must override HKCU 1");
        assert!(p.disable_preview_handlers, "HKLM 1 must override HKCU 0");
        assert!(p.disable_history, "HKCU applies when HKLM leaves key unset");
        assert_eq!(p.audit_log_level, AuditLogLevel::Error, "HKLM log level must override HKCU");
    }

    #[test]
    fn hkcu_overrides_enterprise_default_when_hklm_absent() {
        let hkcu = PolicyLayer {
            disable_external_links: Some(0),
            disable_thumb_cache: Some(1),
            disable_local_logging: Some(1),
            disable_removable_media_preview: Some(1),
            disable_admin_helper: Some(0),
            audit_log_level: Some("INFO".into()),
            ..Default::default()
        };
        let p = EnterprisePolicy::resolve(EnterprisePolicy::enterprise_defaults(), &PolicyLayer::default(), &hkcu);
        assert!(!p.disable_external_links);
        assert!(p.disable_thumb_cache);
        assert!(p.disable_local_logging);
        assert!(p.disable_removable_media_preview);
        assert!(!p.disable_admin_helper);
        assert_eq!(p.audit_log_level, AuditLogLevel::Info);
    }

    #[test]
    fn invalid_audit_log_level_is_ignored_and_falls_back() {
        assert_eq!(AuditLogLevel::parse("off"), Some(AuditLogLevel::Off));
        assert_eq!(AuditLogLevel::parse("ERROR"), Some(AuditLogLevel::Error));
        assert_eq!(AuditLogLevel::parse(" warn "), Some(AuditLogLevel::Warn));
        assert_eq!(AuditLogLevel::parse("info"), Some(AuditLogLevel::Info));
        assert_eq!(AuditLogLevel::parse("debug"), None);
        assert_eq!(AuditLogLevel::parse("trace"), None);
        assert_eq!(AuditLogLevel::parse(""), None);
        assert_eq!(AuditLogLevel::parse("verbose"), None);

        let hklm = PolicyLayer {
            audit_log_level: Some("debug".into()),
            ..Default::default()
        };
        let hkcu = PolicyLayer {
            audit_log_level: Some("error".into()),
            ..Default::default()
        };
        let p = EnterprisePolicy::resolve(EnterprisePolicy::enterprise_defaults(), &hklm, &hkcu);
        assert_eq!(p.audit_log_level, AuditLogLevel::Error, "invalid HKLM value must fall back to valid HKCU");

        let invalid_both = PolicyLayer {
            audit_log_level: Some("bogus".into()),
            ..Default::default()
        };
        let p2 = EnterprisePolicy::resolve(EnterprisePolicy::enterprise_defaults(), &invalid_both, &invalid_both);
        assert_eq!(p2.audit_log_level, AuditLogLevel::Warn, "invalid values in both hives fall back to enterprise default");
    }

    #[test]
    fn non_zero_dword_values_enable_restriction() {
        let hklm = PolicyLayer {
            disable_history: Some(42),
            disable_thumb_cache: Some(u32::MAX),
            ..Default::default()
        };
        let p = EnterprisePolicy::resolve(EnterprisePolicy::enterprise_defaults(), &hklm, &PolicyLayer::default());
        assert!(p.disable_history);
        assert!(p.disable_thumb_cache);
    }

    #[test]
    fn read_only_overlay_does_not_mutate_user_preferences() {
        let user = PolicyOverlay {
            thumb_disk_cache: true,
            thumb_cache_mb: Some(128),
            palette_folder_history: true,
            quick_search_recent: true,
            recent_arrivals: true,
            look_system_wide: true,
        };
        let user_copy = user;
        let policy = EnterprisePolicy {
            disable_thumb_cache: true,
            disable_history: true,
            disable_system_wide_quick_look: true,
            disable_local_logging: false,
            audit_log_level: AuditLogLevel::Off,
            ..EnterprisePolicy::enterprise_defaults()
        };
        let effective = user.apply(&policy);
        assert_eq!(user, user_copy, "underlying user preferences must stay untouched");
        assert!(!effective.thumb_disk_cache);
        assert!(effective.thumb_cache_disabled);
        assert_eq!(effective.thumb_cache_mb, Some(0));
        assert_eq!(policy.thumb_cache_budget_bytes(user.thumb_cache_mb), 0);
        assert!(!effective.palette_folder_history);
        assert!(!effective.quick_search_recent);
        assert!(!effective.recent_arrivals);
        assert!(!effective.look_system_wide);
        assert!(!effective.local_logging, "AuditLogLevel::Off must disable local logging");
        assert!(!effective.self_registration);
        assert!(!effective.external_links);
        assert!(!effective.admin_helper);
    }

    #[test]
    fn external_url_detection_blocks_web_and_allows_local_and_unc() {
        assert!(is_external_url("https://github.com/gelenmedya/rustyfiles"));
        assert!(is_external_url("HTTP://example.com"));
        assert!(is_external_url("mailto:test@example.com"));
        assert!(is_external_url("ms-windows-store://pdp/?ProductId=9NBLGGH4NNS1"));
        assert!(is_external_url("ms-windows-store:"));
        assert!(is_external_url("msteams:"));
        assert!(is_external_url("webcal://example.com/calendar.ics"));
        assert!(is_external_url("www.example.com"));
        assert!(is_external_url("WWW.EXAMPLE.COM/path"));
        assert!(is_external_url("tel:+15551234567"));
        assert!(is_external_url("zoommtg://zoom.us/join"));
        assert!(!is_external_url(r"C:\dir\a.pdf"));
        assert!(!is_external_url(r"C:\Users\Public\doc.pdf"));
        assert!(!is_external_url(r"\\server\share\a.pdf"));
        assert!(!is_external_url(r"\\fileserver\share\report.xlsx"));
        assert!(!is_external_url("file:///C:/a.pdf"));
        assert!(!is_external_url("shell:Desktop"));
        assert!(!is_external_url("docs/readme.md"));
        assert!(!is_external_url("::{20D04FE0-3AEA-1069-A2D8-08002B30309D}"));
    }
}
