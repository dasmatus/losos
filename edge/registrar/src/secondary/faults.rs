//! What is wrong with a cluster's file or message.

use super::{fresh, plain_url, ClusterFile, SyncMsg, MIN_SECRET_LEN};
use crate::relay::{dns_label, MAX_RELAYED};

impl ClusterFile {
    /// Why the file cannot be used, or `None`.
    #[must_use]
    pub fn fault(&self) -> Option<&'static str> {
        if !dns_label(&self.name) {
            Some("the cluster name is not a DNS label")
        } else if !dns_label(&self.member) {
            Some("the member name is not a DNS label")
        } else if self.secret.len() < MIN_SECRET_LEN
            || !self.secret.bytes().all(|b| b.is_ascii_hexdigit())
        {
            Some("the secret is not at least 32 hex characters")
        } else if self.peers.iter().any(|p| !plain_url(p)) {
            Some("a peer is not an http(s) URL")
        } else {
            None
        }
    }
}

impl SyncMsg {
    /// Why a received message is not taken, or `None`.
    #[must_use]
    pub fn fault(&self, own: &ClusterFile, now: u64) -> Option<&'static str> {
        if self.cluster != own.name {
            Some("it is for another cluster")
        } else if self.member == own.member {
            Some("it carries this edge gateway's own name")
        } else if !dns_label(&self.member) {
            Some("the member name is not a DNS label")
        } else if !plain_url(&self.url) {
            Some("the sender's URL is not an http(s) URL")
        } else if !fresh(self.at, now) {
            Some("its clock is more than five minutes from this edge gateway's")
        } else if self.boxes.len() > MAX_RELAYED {
            Some("it lists more boxes than a gateway serves")
        } else {
            None
        }
    }
}
