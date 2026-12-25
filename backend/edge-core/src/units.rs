//! The systemd units that follow the edge the box uses.

/// Units lososd drives together, in the order they are restarted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Units {
    /// The two modules/proxy.nix runs against the chosen edge: the tunnel
    /// first, then the announce that asks the edge to route to it.
    Path,
    /// The mesh units of modules/cluster.nix, restarted when the box moves to
    /// another secondary cluster: the join that fetches the new cluster's
    /// token, then the Docker daemon that joins the Swarm.
    Mesh,
}

impl Units {
    #[must_use]
    pub fn names(self) -> [&'static str; 2] {
        match self {
            Units::Path => [
                "losos-tunnel-client.service",
                "losos-registrar-announce.service",
            ],
            Units::Mesh => ["losos-mesh-join.service", "losos-docker-mesh.service"],
        }
    }
}
