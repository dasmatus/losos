//! hivemind's core: a person's files as encrypted, content-addressed
//! objects that two boxes keep in step by moving only what differs.
//! Pure and `no_std` + `alloc`: the caller does the I/O, the network and the
//! key hand-off. Design: `handbook/docs/in-depth/hivemind.md`.
#![cfg_attr(not(any(test, feature = "aws")), no_std)]

extern crate alloc;

#[cfg(feature = "aws")]
pub mod aes;
pub mod clock;
pub mod codec;
pub mod delta;
pub mod error;
pub mod head;
pub mod hive;
#[cfg(feature = "aws")]
pub mod hybrid;
pub mod id;
pub mod merge;
pub mod object;
pub mod paths;
pub mod seal;
pub mod store;
pub mod walk;

pub use clock::{Order, VersionVector};
pub use delta::Receiver;
pub use error::Error;
pub use head::{Head, Step};
pub use hive::Hive;
pub use id::{ObjectId, PersonKey};
pub use merge::BoxNames;
pub use object::{Entry, Kind, Object};
pub use paths::Leaf;
pub use seal::Seal;
pub use store::{MemStore, Store};
pub use walk::{Scope, Walk};
