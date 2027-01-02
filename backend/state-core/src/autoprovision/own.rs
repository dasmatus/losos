//! The settings that say which box this is. A new box that starts with the
//! settings of another one must not take them.

use alloc::string::String;

use crate::host_name::HostName;
use crate::overrides::Line;

/// One of them, apart from the host name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Own {
    /// The box's name in the mesh's folder.
    MeshName,
    /// Its id and its address at the edge.
    ApplianceId,
    EdgeHostname,
    /// The same two by their older names.
    ProxyApplianceId,
    ProxyHostname,
    /// Its name in the Swarm.
    NodeName,
}

impl Own {
    fn all() -> [Self; 6] {
        [
            Self::MeshName,
            Self::ApplianceId,
            Self::EdgeHostname,
            Self::ProxyApplianceId,
            Self::ProxyHostname,
            Self::NodeName,
        ]
    }

    fn name(self) -> &'static str {
        match self {
            Self::MeshName => "autoprovision.box",
            Self::ApplianceId => "edgeGateway.applianceId",
            Self::EdgeHostname => "edgeGateway.hostname",
            Self::ProxyApplianceId => "proxy.applianceId",
            Self::ProxyHostname => "proxy.hostname",
            Self::NodeName => "cluster.nodeName",
        }
    }

    /// The settings for a new box: these with none of its own in them, and
    /// the stock host name.
    #[must_use]
    pub fn leave_out(overrides: &str) -> String {
        let named = |line: &&str| {
            Line::new(line).assignment().is_some_and(|(key, _)| {
                let key = key.strip_prefix("losos.").unwrap_or(&key);
                Self::all().iter().any(|own| own.name() == key)
            })
        };
        let mut kept = String::with_capacity(overrides.len());
        for line in overrides.lines().filter(|line| !named(line)) {
            kept.push_str(line);
            kept.push('\n');
        }
        HostName::shared_view(&kept)
    }
}

#[cfg(test)]
mod tests;
