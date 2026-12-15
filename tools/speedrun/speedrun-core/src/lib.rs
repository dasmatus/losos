//! speedrun-core: the pure logic of speedrun, with no std, no
//! filesystem and no processes.
//!
//! Files are split into content-defined chunks (see `chunk`), chunks
//! are addressed by their BLAKE3 hash, blobs are chunk lists, trees
//! are nested sorted entries and a snapshot is a commit over a tree
//! whose parents are the previous snapshot of the same workspace (or
//! two parents for a merge). The CLI crate owns every effect: disk,
//! threads, subprocesses. Everything here is a function over a
//! [`store::Store`], which is what makes the merge and sync rules
//! testable against an in-memory store and portable to a no_std or
//! wasm client later.

#![no_std]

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

pub use error::{Error, Result};
pub use hash::ObjectId;
pub use object::{Commit, Object, TreeEntry};
pub use smallvec::InlineVec;
pub use store::Store;
pub use tree::FileMap;
