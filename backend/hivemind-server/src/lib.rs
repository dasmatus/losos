//! losos-hivemind, the service: sealed object files, the Turso index,
//! pairing and the link between boxes. `main.rs` wires them to sockets.

pub mod files;
pub mod frames;
pub mod handshake;
pub mod index;
pub mod link;
pub mod pairing;
pub mod public;
pub mod serve;
pub mod service;
