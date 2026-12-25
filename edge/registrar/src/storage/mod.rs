//! Bought storage as Docker Swarm services: one per order, on the seller's
//! box, running restic's REST server on a volume there (driver `losos`,
//! `backend/volumes`). Each listens at a [`Berth`] of its box, which the
//! box's tunnel carries to the edge; the backup door (`server/storage`)
//! leads there. A lapsed one is scaled to nothing and keeps its volume.

mod berth;
mod links;
mod order;
mod service;

#[cfg(test)]
mod tests;

pub use berth::Berth;
pub use links::Links;
pub use order::{Stage, StorageOrder};
pub use service::{Bought, StoreServer};
