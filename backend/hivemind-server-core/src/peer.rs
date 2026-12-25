//! A box this one is paired with.

use alloc::string::String;
use alloc::vec::Vec;

/// A paired box as the index keeps it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(name), build)]
pub struct Peer {
    name: String,
    public: Vec<u8>,
    url: String,
}
