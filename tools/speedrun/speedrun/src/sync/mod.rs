//! Sync for the current workspace against a bare speedrun directory
//! (or a repo root). The transfer set is planned by core: objects
//! the far side already stores — from any workspace, any past push —
//! are never sent again, and content-defined chunks make a one-line
//! edit a handful of small objects. Every sync prints its object
//! and byte counts so the cheapness is checkable, not asserted.
//!
//! Files: `transfer` plans and copies objects, `push`, `pull` and
//! `clone` are the three commands.

mod clone;
mod pull;
mod push;
mod transfer;

pub use clone::clone;
pub use pull::pull;
pub use push::push;
