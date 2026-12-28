//! The paired boxes as the control socket's `peers` lists them.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::fingerprint::Fingerprint;
use crate::peer::Peer;

/// The answer to `peers`.
pub struct Roster;

impl Roster {
    /// Every paired box as three tab-separated words, its name, address and
    /// fingerprint, sorted by name.
    #[must_use]
    pub fn words(mut peers: Vec<Peer>) -> String {
        peers.sort_by(|one, two| one.name().cmp(two.name()));
        let words: Vec<String> = peers
            .iter()
            .map(|peer| {
                let key = Fingerprint::of(peer.public());
                format!("{}\t{}\t{key}", peer.name(), peer.url())
            })
            .collect();
        words.join("\t")
    }
}
