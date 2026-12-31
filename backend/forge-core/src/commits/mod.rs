//! One commit as its page reads it, and taking a branch back to it.

mod page;
mod restoring;

pub use page::{BranchSince, CommitPage};
pub use restoring::{RestoreAsk, Restoring};

#[cfg(test)]
mod tests;
