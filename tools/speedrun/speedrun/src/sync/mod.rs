//! Sync of the current workspace with a bare speedrun folder or a repo:
//! objects the far side has are never sent again, and every sync prints its
//! object and byte counts. Files: `transfer` plans and copies objects,
//! `push`, `pull` and `clone` are the commands.

mod clone;
mod pull;
mod push;
mod transfer;

pub(crate) use clone::*;
pub(crate) use transfer::*;
