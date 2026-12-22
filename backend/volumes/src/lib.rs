//! losos-volumes: a Docker volume kept in several copies on paired boxes.
//!
//! One box at a time mounts a volume and writes it ([`writer::Writer`]);
//! every flush reaches a majority of the copies ([`store::Store`]) before
//! it returns, so the volume survives a minority of its boxes going away.

mod attach;
pub mod block;
pub mod catch_up;
pub mod closing;
pub mod commit;
pub mod copy;
pub mod device;
pub mod docker;
pub mod keeping;
pub mod link;
mod making;
pub mod message;
pub mod mounts;
pub mod nbd;
pub mod nbd_hello;
pub mod open;
pub mod options;
pub mod placing;
pub mod plugin;
pub mod record;
pub mod rejoin;
pub mod relay;
pub mod shelf;
pub mod staging;
pub mod state;
pub mod store;
pub mod tidy;
pub mod writer;
