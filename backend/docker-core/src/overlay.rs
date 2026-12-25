//! Where a daemon's Swarm carries its overlay networks between boxes.

use alloc::string::{String, ToString as _};
use core::net::IpAddr;
use serde_json::{json, Value};

/// The box's address on the encrypted data path
/// (`modules/docker/swarm-link.nix`), or none on a machine without one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Overlay(Option<IpAddr>);

impl Overlay {
    /// The address in the file the box writes at boot; empty text is none.
    #[must_use]
    pub fn read(text: &str) -> Self {
        Self(text.trim().parse().ok())
    }

    /// The address to give other boxes, from the one the kernel would send
    /// from: a loopback or unset one reaches nobody.
    #[must_use]
    pub fn advertised(source: IpAddr) -> Option<String> {
        (!source.is_loopback() && !source.is_unspecified()).then(|| source.to_string())
    }

    /// Addresses for init and join. Inside pasta's namespace the box's own
    /// address is not the namespace's, so listen on all and advertise it.
    #[must_use]
    pub fn addresses(self, advertise: &str) -> Value {
        let mut body = json!({ "ListenAddr": "0.0.0.0:2377", "AdvertiseAddr": advertise });
        if let Some(address) = self.0 {
            body["DataPathAddr"] = json!(address);
        }
        body
    }

    /// The network every mesh Swarm starts with. The data path encrypts all
    /// of it; Swarm's own encryption is asked for only where there is none.
    #[must_use]
    pub fn mesh_network(self) -> Value {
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
