//! What a box tells its edge about hivemind (`edge.json`, which the
//! heartbeat carries), and reading the candidates the edge names back.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use losos_hivemind::hybrid::SignPublic;

use crate::fingerprint::Fingerprint;
use crate::peer::Peer;
use crate::public::PublicBytes;

/// `edge.json` and its answer.
pub struct EdgeDocument;

impl EdgeDocument {
    /// The document the heartbeat sends: hex only, so written by hand.
    #[must_use]
    pub fn text(public: &SignPublic, standby: bool, peers: &[Peer]) -> String {
        let key = Fingerprint::of(&PublicBytes::encode(public));
        let peers: Vec<String> = peers
            .iter()
            .map(|peer| format!("\"{}\"", Fingerprint::of(peer.public())))
            .collect();
        format!(
            "{{\"key\":\"{key}\",\"standby\":{standby},\"peers\":[{}]}}\n",
            peers.join(",")
        )
    }

    /// The paired boxes behind the fingerprints in `candidates`, one a
    /// line, sorted; a fingerprint of no paired box is left out.
    #[must_use]
    pub fn candidates(text: &str, peers: &[Peer]) -> Vec<String> {
        let mut names: Vec<String> = text
            .lines()
            .filter_map(|key| {
                let peer = peers
                    .iter()
                    .find(|peer| Fingerprint::of(peer.public()) == key.trim());
                peer.map(|peer| peer.name().clone())
            })
            .collect();
        names.sort();
        names.dedup();
        names
    }
}

#[cfg(test)]
mod tests;
