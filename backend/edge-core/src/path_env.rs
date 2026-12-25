//! The path, as the tunnel units read it: one file on /run in systemd
//! `EnvironmentFile=` syntax, which tells modules/proxy.nix's two units which
//! edge to dial.

use alloc::string::{String, ToString};
use core::fmt::Write as _;
use losos_edge_path::{
    bracketed_host, cluster_name, dns_label, host_of, plain_endpoint, EdgePath, Source, Tier,
};

/// The variables of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathEnv {
    Url,
    Tunnel,
    Source,
    Tier,
    Cluster,
    OfficialCluster,
    TunnelPin,
}

impl PathEnv {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            PathEnv::Url => "LOSOS_EDGE_PATH_URL",
            PathEnv::Tunnel => "LOSOS_EDGE_PATH_TUNNEL",
            PathEnv::Source => "LOSOS_EDGE_PATH_SOURCE",
            PathEnv::Tier => "LOSOS_EDGE_PATH_TIER",
            PathEnv::Cluster => "LOSOS_EDGE_PATH_CLUSTER",
            PathEnv::OfficialCluster => "LOSOS_EDGE_PATH_OFFICIAL_CLUSTER",
            PathEnv::TunnelPin => "LOSOS_EDGE_PATH_TUNNEL_PIN",
        }
    }

    /// This variable out of a file [`PathEnv::render`] wrote.
    #[must_use]
    pub fn value_in(self, env: &str) -> Option<&str> {
        env.lines()
            .filter_map(|line| line.split_once('='))
            .find(|(name, _)| *name == self.as_str())
            .map(|(_, value)| value)
    }

    /// The file for a chosen path. Every value is one the box constructed
    /// from a validated URL or endpoint (`plain_http_url`, `plain_endpoint`),
    /// a DNS label checked when it was read off the edge, or a path it named
    /// itself, so none needs quoting under systemd's rules.
    #[must_use]
    pub fn render(path: &EdgePath, tunnel_pin: Option<&str>) -> String {
        let source = match path.source() {
            Source::Lan => "lan",
            Source::Configured => "configured",
        };
        let mut out = String::new();
        for (variable, value) in [
            (PathEnv::Url, Some(path.url().as_str())),
            (PathEnv::Tunnel, Some(path.tunnel().as_str())),
            (PathEnv::Source, Some(source)),
            (PathEnv::Tier, Some(path.tier().as_str())),
            (PathEnv::Cluster, path.cluster().as_deref()),
            (PathEnv::OfficialCluster, path.official_cluster().as_deref()),
            (PathEnv::TunnelPin, tunnel_pin),
        ] {
            if let Some(value) = value {
                let _ = writeln!(out, "{}={value}", variable.as_str());
            }
        }
        out
    }

    /// The path a file [`PathEnv::render`] wrote describes, as far as it
    /// says: what a box held by a custom domain keeps dialling. `None` for a
    /// file without a URL and a tunnel endpoint.
    #[must_use]
    pub fn path(env: &str) -> Option<EdgePath> {
        let url = PathEnv::Url.value_in(env)?.to_string();
        let tunnel = PathEnv::Tunnel.value_in(env)?.to_string();
        if url.is_empty() || !plain_endpoint(&tunnel) {
            return None;
        }
        let source = match PathEnv::Source.value_in(env) {
            Some("configured") => Source::Configured,
            _ => Source::Lan,
        };
        let tier = match PathEnv::Tier.value_in(env) {
            Some("tertiary") => Tier::Tertiary,
            Some("secondary") => Tier::Secondary,
            _ if source == Source::Configured => Tier::Tertiary,
            _ => Tier::Secondary,
        };
        Some(
            EdgePath::build()
                .name(bracketed_host(&url))
                .cluster(
                    PathEnv::Cluster
                        .value_in(env)
                        .filter(|cluster| cluster_name(cluster))
                        .map(str::to_string),
                )
                .member(None)
                .official_cluster(
                    PathEnv::OfficialCluster
                        .value_in(env)
                        .filter(|cluster| dns_label(cluster))
                        .map(str::to_string),
                )
                .url(url)
                .source(source)
                .tunnel(tunnel)
                .tier(tier)
                .done(),
        )
    }

    /// Whether a new path moves the box to another secondary cluster, which
    /// is when the mesh join runs again: both the old and the new path run
    /// through one, and not the same. A failover inside a cluster, or out to
    /// an official edge and back, is not a move.
    #[must_use]
    pub fn moved_cluster(prev_env: Option<&str>, next_env: Option<&str>) -> bool {
        let prev = prev_env.and_then(|env| PathEnv::Cluster.value_in(env));
        let next = next_env.and_then(|env| PathEnv::Cluster.value_in(env));
        matches!((prev, next), (Some(prev), Some(next)) if prev != next)
    }

    /// The file name a LAN edge's tunnel certificate is pinned under: its
    /// registrar's host and port with anything outside `[A-Za-z0-9.-]`
    /// replaced, so two edges never share a pin and the name is safe in a
    /// shell.
    #[must_use]
    pub fn pin_file_name(url: &str) -> String {
        let safe: String = host_of(url)
            .chars()
            .map(|character| match character {
                '.' | '-' => character,
                _ if character.is_ascii_alphanumeric() => character,
                _ => '_',
            })
            .collect();
        alloc::format!("{}.pin", safe.trim_matches('_'))
    }
}
