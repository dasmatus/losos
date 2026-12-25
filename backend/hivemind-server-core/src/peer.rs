//! A box this one is paired with.

use alloc::string::String;
use alloc::vec::Vec;

/// A paired box as the index keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peer {
    pub name: String,
    pub public: Vec<u8>,
    pub url: String,
}
