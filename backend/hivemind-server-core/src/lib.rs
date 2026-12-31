//! What the losos-hivemind service decides: which words lososd may say,
//! which frames a paired box may send, and what proves a pairing. The
//! sockets, files and the index are `losos-hivemind-server`'s.
#![no_std]

extern crate alloc;

pub mod admission;
pub mod batches;
pub mod certs;
pub mod control;
pub mod edge_document;
pub mod exchange;
pub mod fingerprint;
pub mod frames;
pub mod handshake;
pub mod hello;
pub mod hex;
pub mod host_name;
pub mod listed;
pub mod pairing;
pub mod peer;
pub mod public;
pub mod question;
pub mod role;
pub mod roster;
pub mod signature;
#[cfg(feature = "aws")]
mod signed;
pub mod welcome;
pub mod writer;
