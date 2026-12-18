//! The settings form, the web UI's `use-settings-form.ts` in a terminal.
//!
//! `/api/apply` takes the WHOLE of `modules/overrides.nix`, so the draft is
//! a complete settings document and every pane edits a slice of it; Apply
//! writes all twelve lines plus every other line the file already carries,
//! the way the web UI's `buildOverridesNix` does. Nothing takes effect until
//! Apply, and Apply asks before it starts a rebuild. The shell polls
//! `/api/status` while one runs.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::toggle::Toggle;
use crate::i18n::t;

/// GET /api/settings, the twelve settings the panes own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub sharing_my_storage: Toggle,
    pub host_name: String,
    pub gpu_enable: Toggle,
    pub proxy_enable: Toggle,
    pub cluster_enable: Toggle,
    pub share_compute: Toggle,
    pub compute_window_start: String,
    pub compute_window_end: String,
    pub hardening_apparmor: Toggle,
    pub hardening_malloc: Toggle,
    pub hardening_nosmt: Toggle,
    pub hardening_usbguard: Toggle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingKey {
    SharingMyStorage,
    HostName,
    GpuEnable,
    ProxyEnable,
    ClusterEnable,
    ShareCompute,
    ComputeWindowStart,
    ComputeWindowEnd,
    HardeningApparmor,
    HardeningMalloc,
    HardeningNosmt,
    HardeningUsbguard,
}

impl SettingKey {
    pub const ALL: [SettingKey; 12] = [
        SettingKey::SharingMyStorage,
        SettingKey::HostName,
        SettingKey::GpuEnable,
        SettingKey::ProxyEnable,
        SettingKey::ClusterEnable,
        SettingKey::ShareCompute,
        SettingKey::ComputeWindowStart,
        SettingKey::ComputeWindowEnd,
        SettingKey::HardeningApparmor,
        SettingKey::HardeningMalloc,
        SettingKey::HardeningNosmt,
        SettingKey::HardeningUsbguard,
    ];
}

/// A value a control writes into the draft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingValue {
    Bool(bool),
    Text(String),
}

impl Settings {
    fn bool_mut(&mut self, key: SettingKey) -> Option<&mut Toggle> {
        Some(match key {
            SettingKey::SharingMyStorage => &mut self.sharing_my_storage,
            SettingKey::GpuEnable => &mut self.gpu_enable,
            SettingKey::ProxyEnable => &mut self.proxy_enable,
            SettingKey::ClusterEnable => &mut self.cluster_enable,
            SettingKey::ShareCompute => &mut self.share_compute,
            SettingKey::HardeningApparmor => &mut self.hardening_apparmor,
            SettingKey::HardeningMalloc => &mut self.hardening_malloc,
            SettingKey::HardeningNosmt => &mut self.hardening_nosmt,
            SettingKey::HardeningUsbguard => &mut self.hardening_usbguard,
            _ => return None,
        })
    }

    fn text_mut(&mut self, key: SettingKey) -> Option<&mut String> {
        Some(match key {
            SettingKey::HostName => &mut self.host_name,
            SettingKey::ComputeWindowStart => &mut self.compute_window_start,
            SettingKey::ComputeWindowEnd => &mut self.compute_window_end,
            _ => return None,
        })
    }

    #[must_use]
    pub fn get_bool(&self, key: SettingKey) -> bool {
        self.clone().bool_mut(key).is_some_and(|b| b.on())
    }

    pub fn set(&mut self, key: SettingKey, value: SettingValue) {
        match value {
            SettingValue::Bool(v) => {
                if let Some(b) = self.bool_mut(key) {
                    *b = Toggle::from(v);
                }
            }
            SettingValue::Text(v) => {
                if let Some(s) = self.text_mut(key) {
                    *s = v;
                }
            }
        }
    }

    fn differs(&self, other: &Settings, key: SettingKey) -> bool {
        let (mut a, mut b) = (self.clone(), other.clone());
        if let (Some(x), Some(y)) = (a.bool_mut(key), b.bool_mut(key)) {
            return x != y;
        }
        a.text_mut(key) != b.text_mut(key)
    }
}

/// `"…"` with `\`, `"` and `${` escaped: the web UI's `nixString`.
#[must_use]
pub fn nix_string(value: &str) -> String {
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace("${", "\\${")
    )
}

fn nix_bool(value: bool) -> &'static str {
    if value {
        "true"
    } else {
        "false"
    }
}

/// The twelve `losos.*` names the lines below always write.
pub const OWNED_NAMES: [&str; 12] = [
    "sharingMyStorage",
    "hostName",
    "gpu.enable",
    "edgeGateway.tunnel.enable",
    "cluster.enable",
    "cluster.shareCompute",
    "cluster.computeWindow.start",
    "cluster.computeWindow.end",
    "hardening.apparmor",
    "hardening.malloc",
    "hardening.nosmt",
    "hardening.usbguard",
];

/// The full `modules/overrides.nix` body, as the web UI's
/// `buildOverridesNix` writes it: the twelve, then every other line the
/// file carries, sorted, so the commit lososd makes shows only what changed.
#[must_use]
pub fn build_overrides_nix(s: &Settings, extra: &[(String, String)]) -> String {
    let mut extra: Vec<&(String, String)> = extra
        .iter()
        .filter(|(name, _)| !OWNED_NAMES.contains(&name.as_str()))
        .collect();
    extra.sort_by(|a, b| a.0.cmp(&b.0));
    let mut lines = vec![
        "{ ... }:".to_string(),
        "{".to_string(),
        format!(
            "  losos.sharingMyStorage = {};",
            nix_bool(s.sharing_my_storage.on())
        ),
        format!("  losos.hostName = {};", nix_string(&s.host_name)),
        format!("  losos.gpu.enable = {};", nix_bool(s.gpu_enable.on())),
        format!(
            "  losos.edgeGateway.tunnel.enable = {};",
            nix_bool(s.proxy_enable.on())
        ),
        format!(
            "  losos.cluster.enable = {};",
            nix_bool(s.cluster_enable.on())
        ),
        format!(
            "  losos.cluster.shareCompute = {};",
            nix_bool(s.share_compute.on())
        ),
        format!(
            "  losos.cluster.computeWindow.start = {};",
            nix_string(&s.compute_window_start)
        ),
        format!(
            "  losos.cluster.computeWindow.end = {};",
            nix_string(&s.compute_window_end)
        ),
        format!(
            "  losos.hardening.apparmor = {};",
            nix_bool(s.hardening_apparmor.on())
        ),
        format!(
            "  losos.hardening.malloc = {};",
            nix_bool(s.hardening_malloc.on())
        ),
        format!(
            "  losos.hardening.nosmt = {};",
            nix_bool(s.hardening_nosmt.on())
        ),
        format!(
            "  losos.hardening.usbguard = {};",
            nix_bool(s.hardening_usbguard.on())
        ),
    ];
    for (name, value) in extra {
        lines.push(format!("  losos.{name} = {value};"));
    }
    lines.push("}".to_string());
    lines.push(String::new());
    lines.join("\n")
}

/// Every other `losos.<name>` the box's file carries now: the options the
/// Advanced pane reports as set, and the stray lines.
#[must_use]
pub fn extras_of(options: &Value) -> Vec<(String, String)> {
    let mut extra = Vec::new();
    for option in options["options"].as_array().into_iter().flatten() {
        if let (Some(name), Some(set)) = (option["name"].as_str(), option["set"].as_str()) {
            if !OWNED_NAMES.contains(&name) {
                extra.push((name.to_string(), set.to_string()));
            }
        }
    }
    for stray in options["stray"].as_array().into_iter().flatten() {
        if let (Some(key), Some(value)) = (stray["key"].as_str(), stray["value"].as_str()) {
            extra.push((key.to_string(), value.to_string()));
        }
    }
    extra
}

#[must_use]
pub fn is_valid_time(value: &str) -> bool {
    let b = value.as_bytes();
    b.len() == 5
        && b[2] == b':'
        && b[0].is_ascii_digit()
        && b[1].is_ascii_digit()
        && b[3].is_ascii_digit()
        && b[4].is_ascii_digit()
        && ((b[0] == b'0' || b[0] == b'1') || (b[0] == b'2' && b[1] <= b'3'))
        && b[3] <= b'5'
}

/// An RFC 1123 label: what the web UI's `HOSTNAME_PATTERN` accepts.
#[must_use]
pub fn is_valid_host_name(value: &str) -> bool {
    let b = value.as_bytes();
    let alnum = |c: &u8| c.is_ascii_alphanumeric();
    !b.is_empty()
        && b.len() <= 63
        && alnum(&b[0])
        && alnum(&b[b.len() - 1])
        && b.iter().all(|c| alnum(c) || *c == b'-')
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Problems {
    pub host_name: Option<String>,
    pub compute_window: Option<String>,
}

pub fn problems_of(draft: Option<&Settings>) -> Problems {
    let Some(d) = draft else {
        return Problems::default();
    };
    let host_name = if d.host_name.is_empty() {
        Some("settings.form.hostEmpty")
    } else if d.host_name.len() > 63 {
        Some("settings.form.hostTooLong")
    } else if !is_valid_host_name(&d.host_name) {
        Some("settings.form.hostChars")
    } else {
        None
    };
    Problems {
        host_name: host_name.map(t),
        compute_window: (!(is_valid_time(&d.compute_window_start)
            && is_valid_time(&d.compute_window_end)))
        .then(|| t("settings.form.window")),
    }
}

/// A rebuild in flight: its title and the box's last line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rebuild {
    pub title: String,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct Form {
    pub saved: Option<Settings>,
    pub draft: Option<Settings>,
    /// GET /api/options, or `{available: false}` when the box has none.
    pub options: Option<Value>,
    /// The other `losos.*` lines, as the web UI's `form.extra`: a live
    /// draft Apply writes, not a reread of the option document.
    pub extra: Vec<(String, String)>,
    pub saved_extra: Vec<(String, String)>,
    pub load_error: Option<String>,
    pub rebuild: Option<Rebuild>,
    /// The rebuild job being watched.
    pub job: Option<String>,
}

fn extra_changes(saved: &[(String, String)], extra: &[(String, String)]) -> usize {
    let a: BTreeMap<&str, &str> = saved
        .iter()
        .map(|(n, v)| (n.as_str(), v.as_str()))
        .collect();
    let b: BTreeMap<&str, &str> = extra
        .iter()
        .map(|(n, v)| (n.as_str(), v.as_str()))
        .collect();
    let keys: BTreeSet<&str> = a.keys().chain(b.keys()).copied().collect();
    keys.iter().filter(|k| a.get(*k) != b.get(*k)).count()
}

impl Form {
    #[must_use]
    pub fn ready(&self) -> bool {
        self.draft.is_some()
    }

    pub fn loaded(&mut self, settings: Settings, options: Value) {
        let extra = extras_of(&options);
        self.saved = Some(settings.clone());
        self.draft = Some(settings);
        self.options = Some(options);
        self.saved_extra.clone_from(&extra);
        self.extra = extra;
        self.load_error = None;
    }

    #[must_use]
    pub fn change_count(&self) -> usize {
        let owned = match (&self.saved, &self.draft) {
            (Some(s), Some(d)) => SettingKey::ALL.iter().filter(|k| s.differs(d, **k)).count(),
            _ => 0,
        };
        owned + extra_changes(&self.saved_extra, &self.extra)
    }

    /// Whether `name` is on in the extra draft, else the option's default.
    #[must_use]
    pub fn extra_on(&self, name: &str) -> bool {
        self.extra
            .iter()
            .find(|(n, _)| n == name)
            .map_or_else(|| self.extra_default(name), |(_, v)| v.trim() == "true")
    }

    #[must_use]
    pub fn extra_default(&self, name: &str) -> bool {
        self.options
            .as_ref()
            .and_then(|o| o["options"].as_array())
            .and_then(|list| list.iter().find(|o| o["name"] == name))
            .and_then(|o| o["default"].as_bool())
            .unwrap_or(false)
    }

    pub fn set_extra_bool(&mut self, name: &str, on: bool) {
        let default = self.extra_default(name);
        self.extra.retain(|(n, _)| n != name);
        if on != default {
            self.extra
                .push((name.to_string(), if on { "true" } else { "false" }.into()));
            self.extra.sort_by(|a, b| a.0.cmp(&b.0));
        }
    }

    #[must_use]
    pub fn dirty(&self) -> bool {
        self.change_count() > 0
    }

    #[must_use]
    pub fn problems(&self) -> Problems {
        problems_of(self.draft.as_ref())
    }

    #[must_use]
    pub fn valid(&self) -> bool {
        self.problems() == Problems::default()
    }

    pub fn set(&mut self, key: SettingKey, value: SettingValue) {
        if let Some(d) = self.draft.as_mut() {
            d.set(key, value);
        }
    }

    pub fn discard(&mut self) {
        self.draft = self.saved.clone();
        self.extra = self.saved_extra.clone();
    }

    /// The body for POST /api/apply.
    #[must_use]
    pub fn apply_body(&self) -> Option<String> {
        let draft = self.draft.as_ref().filter(|_| self.valid())?;
        Some(build_overrides_nix(draft, &self.extra))
    }

    /// The installer fixed this box to keyfile unlock: no TPM.
    #[must_use]
    pub fn no_tpm(&self) -> bool {
        self.options
            .as_ref()
            .and_then(|o| o["options"].as_array())
            .and_then(|list| list.iter().find(|o| o["name"] == "tpm.enable"))
            .is_some_and(|o| o["current"] == Value::Bool(false))
    }
}

#[cfg(test)]
mod tests;
