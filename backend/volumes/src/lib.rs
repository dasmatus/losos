//! losos-volumes: a Docker volume kept in several copies on paired boxes.
//! One box at a time mounts and writes it ([`writer::Writer`]); a flush
//! returns once a majority of the copies ([`store::Store`]) has it. The
//! rules are `losos-volumes-core`'s; the sockets, timers, commands and the
//! copies' files are here.

mod attach;
pub mod closing;
pub mod copy;
pub mod device;
pub mod docker;
mod guests;
pub mod keeping;
mod lease;
pub mod looking;
pub mod mounts;
pub mod moving;
pub mod nbd;
pub mod placing;
pub mod plugin;
pub mod relay;
pub mod rooms;
pub mod sealing;
pub mod share;
pub mod shelf;
mod spare;
pub mod staging;
pub mod store;
pub mod tending;
pub mod timer;
pub mod writer;

pub use losos_volumes_core::{
    block, kept, link, message, options, record, room, scope, state, survey,
};
