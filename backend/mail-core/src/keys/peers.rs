//! The keys a person learned from Autocrypt.

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
};

use serde::{Deserialize, Serialize};

use crate::Limit;

/// One key learned from Autocrypt.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, losos_fields::Fields)]
#[fields(get(key), build)]
pub struct Peer {
    key: String,
    fingerprint: String,
    /// When the message that carried it was sent, RFC 3339.
    seen: String,
}

/// Every key a person learned, by address: `peers.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(transparent)]
pub struct Peers(BTreeMap<String, Peer>);

impl Peers {
    /// Whether a key for `addr` in a message `sent` then is worth keeping:
    /// newer than the one on file, or new while there is room.
    #[must_use]
    pub fn takes(&self, addr: &str, sent: &str) -> bool {
        match self.0.get(addr) {
            Some(peer) => peer.seen.as_str() < sent,
            None => self.0.len() < Limit::Peers.value(),
        }
    }

    pub fn put(&mut self, addr: &str, peer: Peer) {
        self.0.insert(addr.to_string(), peer);
    }

    #[must_use]
    pub fn get(&self, addr: &str) -> Option<&Peer> {
        self.0.get(addr)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
