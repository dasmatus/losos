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
mod copying;
pub mod device;
pub mod docker;
mod held;
pub mod keeping;
pub mod kept;
mod lease;
pub mod link;
pub mod looking;
mod making;
pub mod message;
pub mod mounts;
pub mod moving;
mod naming;
pub mod nbd;
pub mod nbd_hello;
pub mod open;
pub mod options;
pub mod placing;
pub mod plugin;
pub mod record;
pub mod rejoin;
pub mod relay;
pub mod room;
pub mod rooms;
pub mod share;
pub mod shelf;
mod spare;
pub mod staging;
pub mod state;
mod step;
pub mod store;
pub mod survey;
pub mod tidy;
mod walk;
pub mod writer;
