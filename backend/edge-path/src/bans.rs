//! The edges the owner refused.

use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// What is banned (`edge/registrar/src/official.rs`, the same file shape):
/// single edges by registrar URL, whole official clusters by name. Read from
/// `$LOSOS_EDGE_BANS_FILE`, which the ban list's source writes once it has
/// checked it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(edit(edges), new)]
pub struct Bans {
    #[serde(default)]
    edges: Vec<String>,
    #[serde(default)]
    clusters: Vec<String>,
}

impl Bans {
    /// Whether the edge at `url`, in official cluster `cluster`, is banned.
    #[must_use]
    pub fn banned(&self, url: &str, cluster: Option<&str>) -> bool {
        let url = url.trim_end_matches('/');
        self.edges.iter().any(|e| e.trim_end_matches('/') == url)
            || cluster.is_some_and(|c| self.clusters.iter().any(|b| b == c))
    }
}
