//! The settings of `modules/overrides.nix` the control plane reads.

use super::Switch;
use alloc::string::{String, ToString};
use serde::{Deserialize, Serialize};

/// The user-tunable `losos.*` options parsed out of `modules/overrides.nix`.
///
/// Field order matters: this is serialized straight to the settings response
/// and the admin SPA reads these exact key names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(host_name, compute_window_start, compute_window_end),
    copy(
        sharing_my_storage,
        sharing_locally,
        gpu_enable,
        proxy_enable,
        cluster_enable,
        share_compute,
        lend_enable,
        hardening_malloc,
        hardening_nosmt,
        hardening_usbguard
    ),
    with(
        sharing_my_storage,
        sharing_locally,
        proxy_enable,
        cluster_enable,
        share_compute,
        lend_enable
    ),
    take(host_name, compute_window_start, compute_window_end),
    build
)]
pub struct Settings {
    /// `losos.sharingMyStorage`: share storage with the mesh.
    sharing_my_storage: Switch,
    /// `losos.sharingLocally`: share as `kindashared`, with the local
    /// gateways of this box's own network only.
    sharing_locally: Switch,
    /// `losos.hostName`, the box's name on the network.
    host_name: String,
    /// `losos.gpu.enable`.
    gpu_enable: Switch,
    /// `losos.edgeGateway.tunnel.enable`, the tunnel to the edge.
    proxy_enable: Switch,
    /// `losos.cluster.enable`: join the mesh.
    cluster_enable: Switch,
    /// `losos.cluster.shareCompute`: lend CPU at night.
    share_compute: Switch,
    /// `losos.inference.lend.enable`: lend memory to AI models.
    lend_enable: Switch,
    /// The start of the nightly compute window, `HH:MM`, as
    /// `<input type="time">` writes it.
    compute_window_start: String,
    /// Its end. Earlier than the start is legal and wraps midnight, as the
    /// default does.
    compute_window_end: String,
    /// `losos.hardening.malloc`, a hardened allocator, at the cost of
    /// throughput. This file is the only way to change an option on a box
    /// nobody can log in to. `hardening.enable`, the layer that costs
    /// nothing, is not here: nobody switches that off from a web form.
    hardening_malloc: Switch,
    /// `losos.hardening.nosmt`, which halves the core count.
    hardening_nosmt: Switch,
    /// `losos.hardening.usbguard`, which can lock out a keyboard attached to
    /// recover the box.
    hardening_usbguard: Switch,
}

impl Default for Settings {
    /// Mirrors the committed `overrides.nix` body, and supplies the per-field
    /// fallback whenever a key is missing from the file being parsed.
    fn default() -> Self {
        Settings {
            sharing_my_storage: Switch::Off,
            sharing_locally: Switch::Off,
            host_name: "losos".to_string(),
            gpu_enable: Switch::Off,
            proxy_enable: Switch::Off,
            cluster_enable: Switch::Off,
            share_compute: Switch::Off,
            lend_enable: Switch::Off,
            compute_window_start: "23:00".to_string(),
            compute_window_end: "07:00".to_string(),
            hardening_malloc: Switch::Off,
            hardening_nosmt: Switch::Off,
            hardening_usbguard: Switch::Off,
        }
    }
}

impl Settings {
    /// The settings response, with the camelCase key names and the exact field
    /// order `schema.json` fixes.
    #[must_use]
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "sharingMyStorage": self.sharing_my_storage.on(),
            "sharingLocally": self.sharing_locally.on(),
            "hostName": self.host_name,
            "gpuEnable": self.gpu_enable.on(),
            "proxyEnable": self.proxy_enable.on(),
            "clusterEnable": self.cluster_enable.on(),
            "shareCompute": self.share_compute.on(),
            "computeWindowStart": self.compute_window_start,
            "computeWindowEnd": self.compute_window_end,
            "hardeningMalloc": self.hardening_malloc.on(),
            "hardeningNosmt": self.hardening_nosmt.on(),
            "hardeningUsbguard": self.hardening_usbguard.on(),
        })
    }
}
