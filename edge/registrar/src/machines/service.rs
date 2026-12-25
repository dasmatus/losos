//! The Swarm service of one replica.

use serde_json::{json, Value};

use super::{Hosts, Place};
use crate::vms::{Shape, Source, VmProvision};

/// What the market's services and secrets are labelled with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label {
    /// On everything the market made.
    Managed,
    /// The order it belongs to, by its stem.
    Order,
}

impl Label {
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Managed => "losos.market/managed",
            Self::Order => "losos.market/order",
        }
    }

    /// Both labels, for what belongs to the order `stem`.
    #[must_use]
    pub fn both(stem: &str) -> Value {
        json!({ Self::Managed.key(): "true", Self::Order.key(): stem })
    }
}

/// Durations a service's spec carries, in seconds.
#[derive(Debug, Clone, Copy)]
#[repr(u64)]
enum Seconds {
    /// Between two starts of a machine that stopped.
    Restart = 10,
    /// The runner gives the guest 80 to switch off (`supervise.rs`).
    Stop = 95,
    Check = 15,
    /// How long the first start may take: a large image on a slow line.
    Import = 6 * 3600,
}

impl Seconds {
    fn nanos(self) -> u64 {
        self as u64 * 1_000_000_000
    }
}

/// One replica, ready to be made.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct Machine<'a> {
    order: &'a VmProvision,
    shape: Shape,
    /// The replica's name, `<stem>-<n>`: its service, volume and host name.
    name: &'a str,
    place: Place,
    /// The cloud-init secret's `(name, id)`, when the buyer gave one.
    secret: Option<(&'a str, &'a str)>,
    /// Run in software: a test edge without KVM anywhere.
    emulate: bool,
}

impl Machine<'_> {
    /// The image every hosting box holds. Its tag is the contract this file
    /// and `backend/machine` share, not a build.
    fn image() -> &'static str {
        "losos.local/machine:1"
    }

    fn memory_mib(&self) -> u64 {
        self.order.memory_mib().max(self.shape.memory_mib())
    }

    /// What the runner reads from its environment (`backend/machine`).
    fn told(&self) -> Value {
        let source = match self.order.source() {
            Source::Http(from) => json!({ "http": from }),
            Source::Registry(from) => json!({ "registry": from }),
        };
        json!({
            "name": self.name,
            "source": source,
            "cpus": self.shape.cpu(),
            "memory_mib": self.memory_mib(),
            "disk_gib": self.order.disk_gib(),
            "efi": self.order.efi(),
            "port": self.place.box_port(),
            "emulate": self.emulate,
        })
    }

    /// The body of `POST /services/create`.
    #[must_use]
    pub fn spec(&self, stem: &str) -> Value {
        json!({
            "Name": self.name,
            "Labels": Label::both(stem),
            "Mode": { "Replicated": { "Replicas": 1 } },
            "TaskTemplate": {
                "ContainerSpec": self.container(stem),
                "Resources": self.resources(),
                "RestartPolicy": { "Condition": "any", "Delay": Seconds::Restart.nanos() },
                "Placement": { "Constraints": [
                    format!("node.labels.{}=={}", Hosts::label(), self.order.host()),
                ] },
                "Networks": [{ "Target": "host" }],
                "LogDriver": {
                    "Name": "json-file",
                    "Options": { "max-size": "1m", "max-file": "2" },
                },
            },
        })
    }

    /// The container: nothing of its own to write but its volume and a
    /// little memory, and only what it takes to hand files to the guest's
    /// user and become it.
    fn container(&self, stem: &str) -> Value {
        let mut container = json!({
            "Image": Self::image(),
            "Env": [format!("LOSOS_MACHINE={}", self.told())],
            "Mounts": self.mounts(stem),
            "ReadOnly": true,
            "StopGracePeriod": Seconds::Stop.nanos(),
            "CapabilityDrop": ["ALL"],
            "CapabilityAdd": ["CHOWN", "DAC_OVERRIDE", "KILL", "SETGID", "SETUID"],
            "Privileges": { "NoNewPrivileges": true },
            "Healthcheck": {
                "Test": ["CMD", "/bin/losos-machine", "check"],
                "Interval": Seconds::Check.nanos(),
                "Timeout": Seconds::Check.nanos(),
                "StartPeriod": Seconds::Import.nanos(),
                "Retries": 4,
            },
        });
        if let Some((name, id)) = self.secret {
            container["Secrets"] = json!([{
                "SecretID": id,
                "SecretName": name,
                "File": { "Name": "user-data", "UID": "0", "GID": "0", "Mode": 0o400 },
            }]);
        }
        container
    }

    fn mounts(&self, stem: &str) -> Vec<Value> {
        let mut mounts = vec![
            json!({
                "Type": "volume",
                "Source": self.name,
                "Target": "/disk",
                "VolumeOptions": { "Labels": Label::both(stem) },
            }),
            json!({
                "Type": "tmpfs",
                "Target": "/run/machine",
                "TmpfsOptions": { "SizeBytes": 16 << 20, "Mode": 0o1777 },
            }),
        ];
        if !self.emulate {
            mounts.push(json!({ "Type": "bind", "Source": "/dev/kvm", "Target": "/dev/kvm" }));
        }
        mounts
    }

    /// The machine's memory and processors, and half a GiB for QEMU itself.
    /// Swarm places nothing on a box that has not that much left.
    fn resources(&self) -> Value {
        let memory = self.memory_mib() << 20;
        json!({
            "Limits": {
                "NanoCPUs": u64::from(self.shape.cpu()) * 1_000_000_000,
                "MemoryBytes": memory + (512 << 20),
                "Pids": 256,
            },
            "Reservations": { "MemoryBytes": memory },
        })
    }
}
