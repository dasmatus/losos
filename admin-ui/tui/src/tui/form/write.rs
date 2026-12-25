//! The settings as the file the box keeps.

use super::{nix_bool, nix_string, Settings, OWNED_NAMES};
use serde_json::Value;

/// The settings as the file the box keeps.
pub struct OverridesFile;

impl OverridesFile {
    /// The full `modules/overrides.nix` body, as the web UI's
    /// `buildOverridesNix` writes it: the eleven, then every other line the
    /// file carries, sorted, so the commit lososd makes shows only what changed.
    #[must_use]
    pub fn build_overrides_nix(state: &Settings, extra: &[(String, String)]) -> String {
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
                nix_bool(state.sharing_my_storage.on())
            ),
            format!("  losos.hostName = {};", nix_string(&state.host_name)),
            format!("  losos.gpu.enable = {};", nix_bool(state.gpu_enable.on())),
            format!(
                "  losos.edgeGateway.tunnel.enable = {};",
                nix_bool(state.proxy_enable.on())
            ),
            format!(
                "  losos.cluster.enable = {};",
                nix_bool(state.cluster_enable.on())
            ),
            format!(
                "  losos.cluster.shareCompute = {};",
                nix_bool(state.share_compute.on())
            ),
            format!(
                "  losos.cluster.computeWindow.start = {};",
                nix_string(&state.compute_window_start)
            ),
            format!(
                "  losos.cluster.computeWindow.end = {};",
                nix_string(&state.compute_window_end)
            ),
            format!(
                "  losos.hardening.malloc = {};",
                nix_bool(state.hardening_malloc.on())
            ),
            format!(
                "  losos.hardening.nosmt = {};",
                nix_bool(state.hardening_nosmt.on())
            ),
            format!(
                "  losos.hardening.usbguard = {};",
                nix_bool(state.hardening_usbguard.on())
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
}
