//! The Compose documents a job becomes: one for its own container and its
//! services, one for each container action.

mod action;
mod document;
mod names;
mod service;

pub use action::{ActionRun, Build};
pub use document::{JobSpec, Mounts, Project};
pub use names::Names;

#[cfg(test)]
mod tests;
