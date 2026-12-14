//! The on-disk layout and the std halves of snapshots.
//!
//! Layout (main workspace at a repository root):
//! ```text
//! .speedrun/                      the common dir: one object store
//!   objects/aa/bbcc…              every workspace shares these
//!   refs/workspaces/<name>        a workspace's snapshot head
//!   workspaces/<name>/            per-workspace stat + check caches
//! .workspaces/<name>/             a linked workspace's worktree…
//!   .speedrun                     …a pointer file at its root
//! ```
//! Auto-commit is lazy, on purpose: there is no watcher daemon
//! burning cycles on a laptop. The next speedrun invocation in a
//! workspace snapshots whatever changed since its last head — a
//! stat-cache hit makes that check a directory walk of `stat`s, not
//! a re-read of the tree.

mod checkout;
mod checkout_delta;
mod checkout_write;
mod clock;
mod handle;
mod heads;
mod init;
mod merge;
mod pending;
mod scan;
mod scan_hash;
mod snapshot;
mod snapshot_parts;
mod snapshot_record;
mod stat_cache;
mod store;
mod store_read;
mod store_write;
mod walk;
mod walk_level;

pub(crate) use checkout::*;
pub(crate) use checkout_delta::*;
pub(crate) use checkout_write::*;
pub(crate) use clock::*;
pub(crate) use handle::*;
pub(crate) use heads::*;
pub(crate) use init::*;
pub(crate) use merge::*;
pub(crate) use pending::*;
pub(crate) use scan::*;
pub(crate) use scan_hash::*;
pub(crate) use snapshot::*;
pub(crate) use snapshot_parts::*;
pub(crate) use snapshot_record::*;
pub(crate) use stat_cache::*;
pub(crate) use store::*;
pub(crate) use store_read::*;
pub(crate) use store_write::*;
pub(crate) use walk::*;
pub(crate) use walk_level::*;
