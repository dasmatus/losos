//! speedrun-core: speedrun's logic without std, files or processes. Files
//! are content-defined chunks addressed by BLAKE3; blobs list chunks, trees
//! nest sorted entries and a snapshot is a commit over a tree. Everything is
//! a method over a [`store::Store`], so merge and sync are tested in memory.
//! Design notes: `tools/speedrun/DESIGN.md`.

#![no_std]
#![forbid(unsafe_code)]

#[macro_use]
extern crate alloc;

pub mod check;
pub mod chunk;
pub mod diff;
pub mod error;
pub mod gitstream;
pub mod glob;
pub mod hash;
pub mod merge;
pub mod object;
pub mod smallvec;
pub mod store;
pub mod sync;
pub mod tag;
pub mod tree;

pub mod names;
pub mod payload;
pub mod prelude;

pub use error::{Error, Result};
pub use hash::ObjectId;
pub use object::{Commit, Object, TreeEntry};
pub use smallvec::InlineVec;
pub use store::Store;
pub use tree::FileMap;
