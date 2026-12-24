//! Rented virtual machines as Docker Swarm services: one service per replica,
//! pinned to the box that hosts it, running `losos.local/machine` (QEMU,
//! `nix/machine-image.nix`, `backend/machine`) with its disk in a volume of
//! the box. Each listens at a [`Place`] of its box, which the box's tunnel
//! carries to the edge. A lapsed one is scaled to nothing and keeps its disk.

mod hosts;
mod order;
mod place;
mod service;
mod status;

#[cfg(test)]
mod tests;

pub use hosts::Hosts;
pub use order::VmOrder;
pub use place::{Place, Places};
pub use service::{Label, Machine};
pub use status::{ReplicaStatus, Seen};
