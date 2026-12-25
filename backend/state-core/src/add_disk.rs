//! Which disks may join the box's storage. Adding one runs `pvcreate` and
//! `vgextend`, which destroy what is on it, and nobody at a shell would
//! notice a wrong name: so this is mostly refusals. A disk is offered only
//! when nothing on it could be lost and the box still starts with it.

use alloc::string::String;

mod candidate;
mod path;
mod probe;
mod refusal;
mod system;

pub use candidate::Candidate;
pub use path::DiskPath;
pub use probe::{Probe, Signatures};
pub use refusal::Refusal;
pub use system::System;

/// A request to add a disk that is refused, in a sentence the owner can act
/// on. The HTTP layer answers it as a 400.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(names(reason), new)]
#[error("{0}")]
pub struct Invalid(String);

#[cfg(test)]
mod tests;
