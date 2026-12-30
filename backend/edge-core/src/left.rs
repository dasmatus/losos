//! The local edge gateways an administrator left. The box does not go back to
//! one by itself: it is out of the automatic choice until someone connects
//! the box to it again.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use losos_edge_path::{Bans, EdgeStatus};

/// The registrar URLs left, as written one to a line beside `state.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Left {
    urls: Vec<String>,
}

impl Left {
    /// The list as [`Left::render`] wrote it. A line that is not a plain URL
    /// is dropped.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let urls = text
            .lines()
            .map(|line| line.trim().trim_end_matches('/'))
            .filter(|line| losos_edge_path::plain_http_url(line))
            .map(ToString::to_string)
            .collect();
        Self { urls }
    }

    /// One URL to a line; empty for an empty list.
    #[must_use]
    pub fn render(&self) -> String {
        let mut text = self.urls.join("\n");
        if !text.is_empty() {
            text.push('\n');
        }
        text
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.urls.is_empty()
    }

    #[must_use]
    pub fn holds(&self, url: &str) -> bool {
        self.urls
            .iter()
            .any(|left| left == url.trim_end_matches('/'))
    }

    /// Leave the gateway at `url`, with the others of its cluster: they serve
    /// the same boxes, and the next one would take the box straight back.
    pub fn leave(&mut self, url: &str, status: &EdgeStatus) {
        for url in Self::together(url, status) {
            if !self.holds(&url) {
                self.urls.push(url);
            }
        }
    }

    /// Come back to the gateway at `url`, and to the others of its cluster.
    pub fn rejoin(&mut self, url: &str, status: &EdgeStatus) {
        let back = Self::together(url, status);
        self.urls.retain(|left| !back.contains(left));
    }

    /// Come back to every gateway of `cluster`.
    pub fn rejoin_cluster(&mut self, cluster: &str, status: &EdgeStatus) {
        self.urls.retain(|left| {
            !status.edges().iter().any(|edge| {
                edge.url().trim_end_matches('/') == left
                    && losos_edge_path::cluster_key(edge) == cluster
            })
        });
    }

    /// `bans` with the gateways left added, for the path rule.
    #[must_use]
    pub fn banning(&self, mut bans: Bans) -> Bans {
        bans.edges_mut().extend(self.urls.iter().cloned());
        bans
    }

    /// `url` and the gateways the last scan found in its cluster.
    fn together(url: &str, status: &EdgeStatus) -> Vec<String> {
        let url = url.trim_end_matches('/');
        let same = |edge: &&losos_edge_path::Edge| edge.url().trim_end_matches('/') == url;
        let cluster = status
            .edges()
            .iter()
            .find(same)
            .and_then(|edge| edge.cluster().clone());
        let mut urls = alloc::vec![url.to_string()];
        for edge in status.edges() {
            let sibling = cluster.is_some() && *edge.cluster() == cluster;
            let other = edge.url().trim_end_matches('/');
            if sibling && other != url {
                urls.push(other.to_string());
            }
        }
        urls
    }
}
