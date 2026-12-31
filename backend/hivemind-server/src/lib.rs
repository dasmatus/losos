//! losos-hivemind, the service: sealed object files, the Turso index,
//! pairing and the link between boxes. `main.rs` wires them to sockets, and
//! the rules are `losos-hivemind-server-core`'s.

pub mod ask;
pub mod candidates;
pub mod channel;
pub mod desk;
pub mod dialling;
pub mod edge;
pub mod files;
pub mod held_tls;
pub mod index;
pub mod link;
pub mod local;
pub mod pair_link;
pub mod peers;
pub mod pool;
pub mod remote;
pub mod roster;
pub mod serve;
pub mod service;
pub mod shared;
pub mod volumes;
pub mod words;

pub use losos_hivemind_server_core::{control, frames, handshake, hello, hex, pairing, public};
