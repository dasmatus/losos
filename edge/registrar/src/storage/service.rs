//! The Swarm service of one storage order.

use base64::Engine as _;
use serde_json::{json, Value};

use super::Berth;
use crate::machines::{Hosts, Label};

/// A paid storage order still to be made: what was bought, and from whom.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(order_id, gib), build)]
pub struct Bought {
    order_id: String,
    /// The seller's box.
    host: String,
    gib: u64,
}

impl Bought {
    /// The order's volume on the seller's box, `ord-<hex>`.
    #[must_use]
    pub fn volume(order_id: &str) -> String {
        order_id.replace('_', "-").to_ascii_lowercase()
    }

    /// The order's service and secret, `rest-ord-<hex>`.
    #[must_use]
    pub fn server(order_id: &str) -> String {
        format!("rest-{}", Self::volume(order_id))
    }
}

/// An order's server, ready to be made.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct StoreServer<'a> {
    order: &'a Bought,
    berth: Berth,
    /// The id of the secret with [`StoreServer::htpasswd`].
    secret: &'a str,
}

impl StoreServer<'_> {
    /// The user the edge signs in to every order's server as.
    #[must_use]
    pub fn user() -> &'static str {
        "edge"
    }

    /// The server's one account, in rest-server's `{SHA}` form. SHA-1 is
    /// enough here: the password is 32 random bytes, nothing to guess.
    #[must_use]
    pub fn htpasswd(password: &str) -> String {
        let form = &ring::digest::SHA1_FOR_LEGACY_USE_ONLY;
        let digest = ring::digest::digest(form, password.as_bytes());
        let digest = base64::engine::general_purpose::STANDARD.encode(digest);
        format!("{}:{{SHA}}{digest}\n", Self::user())
    }

    /// The body of `POST /services/create`.
    #[must_use]
    pub fn spec(&self) -> Value {
        json!({
            "Name": Bought::server(&self.order.order_id),
            "Labels": self.labels(),
            "Mode": { "Replicated": { "Replicas": 1 } },
            // One box mounts the volume at a time: the old task goes first.
            "UpdateConfig": { "Parallelism": 1, "Order": "stop-first" },
            "TaskTemplate": {
                "ContainerSpec": self.container(),
                "Resources": { "Limits": { "MemoryBytes": 256 << 20, "Pids": 64 } },
                "RestartPolicy": { "Condition": "any", "Delay": 10_000_000_000_u64 },
                "Placement": { "Constraints": [
                    format!("node.labels.{}=={}", Hosts::label(), self.order.host),
                ] },
                "Networks": [{ "Target": "host" }],
                "LogDriver": {
                    "Name": "json-file",
                    "Options": { "max-size": "1m", "max-file": "2" },
                },
            },
        })
    }

    fn labels(&self) -> Value {
        Label::both(&Bought::volume(&self.order.order_id))
    }

    /// The container: nobody, with nothing to write to but the volume. The
    /// image's tag is the contract with the box, not a build
    /// (`nix/images.nix`).
    fn container(&self) -> Value {
        json!({
            "Image": "losos.local/rest-server:1",
            "Command": ["/bin/rest-server"],
            "Args": [
                "--path", "/data",
                "--listen", format!("0.0.0.0:{}", self.berth.box_port()),
                "--htpasswd-file", "/run/secrets/htpasswd",
            ],
            "User": "65534:65534",
            "ReadOnly": true,
            "CapabilityDrop": ["ALL"],
            "Privileges": { "NoNewPrivileges": true },
            "Mounts": [self.volume()],
            "Secrets": [{
                "SecretID": self.secret,
                "SecretName": Bought::server(&self.order.order_id),
                "File": { "Name": "htpasswd", "UID": "65534", "GID": "65534", "Mode": 0o400 },
            }],
        })
    }

    /// One copy, on the box that sold the room: the driver keeps more only
    /// between boxes of one owner.
    fn volume(&self) -> Value {
        json!({
            "Type": "volume",
            "Source": Bought::volume(&self.order.order_id),
            "Target": "/data",
            "VolumeOptions": {
                "Labels": self.labels(),
                "DriverConfig": {
                    "Name": "losos",
                    "Options": { "size": format!("{}G", self.order.gib), "copies": "1" },
                },
            },
        })
    }
}
