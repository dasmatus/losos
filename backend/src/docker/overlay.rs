//! Where a daemon's Swarm carries its overlay networks between boxes.

use serde_json::{json, Value};
use std::net::IpAddr;

/// The box's address on the encrypted data path
/// (`modules/docker/swarm-link.nix`), or none on a machine without one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Overlay(pub(super) Option<IpAddr>);

impl Overlay {
    /// The address the box wrote at boot.
    pub(super) fn of_this_box() -> Self {
        let dir = std::env::var("LOSOS_SWARM_NET_DIR")
            .unwrap_or_else(|_| "/run/losos-swarm-net".to_string());
        let text = std::fs::read_to_string(format!("{dir}/address")).unwrap_or_default();
        Self(text.trim().parse().ok())
    }

    /// Addresses for init and join. Inside pasta's namespace the box's own
    /// address is not the namespace's, so listen on all and advertise it.
    pub(super) fn addresses(self, advertise: &str) -> Value {
        let mut body = json!({ "ListenAddr": "0.0.0.0:2377", "AdvertiseAddr": advertise });
        if let Some(address) = self.0 {
            body["DataPathAddr"] = json!(address);
        }
        body
    }

    /// The network every mesh Swarm starts with. The data path encrypts all
    /// of it; Swarm's own encryption is asked for only where there is none.
    pub(super) fn mesh_network(self) -> Value {
        let mut network = json!({
            "Name": "losos-mesh",
            "Driver": "overlay",
            "Attachable": true,
            "CheckDuplicate": true
        });
        if self.0.is_none() {
            network["Options"] = json!({ "encrypted": "true" });
        }
        network
    }
}
