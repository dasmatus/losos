//! The accounts whose Docker daemons may be in a Swarm.

use alloc::{format, string::String};
use losos_plugin::Config;

/// An account with a daemon of its own (`modules/docker.nix`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Account {
    Notshared,
    Shared,
    Kindashared,
    /// The mesh's own daemon, on a box or an edge that has one.
    Mesh,
}

impl Account {
    /// Every account, live on this box or not.
    #[must_use]
    pub fn all() -> [Self; 4] {
        [Self::Notshared, Self::Shared, Self::Kindashared, Self::Mesh]
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Notshared => "notshared",
            Self::Shared => "shared",
            Self::Kindashared => "kindashared",
            Self::Mesh => "mesh",
        }
    }

    /// The daemon's socket as the manifest's `http` list has it.
    #[must_use]
    pub fn socket(self) -> String {
        let dir = Config::get_or("docker", "/run/losos-docker");
        format!("unix:{dir}/{}/docker.sock", self.name())
    }
}
