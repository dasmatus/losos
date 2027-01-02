//! What the hints in LosOS Repos' diffs need to know about a repository.
//! The language servers run in the reader's browser; this says which files
//! they are given, and what crates there are, since no Cargo runs there.
#![no_std]

extern crate alloc;

mod cargo;
mod wanted;

pub use cargo::{Crates, Target};
pub use wanted::Speaks;
