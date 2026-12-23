//! losos-hivemind, the service: sealed object files, the Turso index,
//! pairing and the link between boxes. `main.rs` wires them to sockets.

pub mod ask;
pub mod candidates;
pub mod channel;
pub mod control;
pub mod desk;
pub mod edge;
pub mod files;
pub mod frames;
pub mod handshake;
pub mod held_tls;
pub mod hello;
pub mod hex;
pub mod index;
pub mod link;
pub mod local;
pub mod pair_link;
pub mod pairing;
pub mod peers;
pub mod public;
pub mod remote;
pub mod roster;
pub mod serve;
pub mod service;
pub mod shared;
pub mod volumes;
