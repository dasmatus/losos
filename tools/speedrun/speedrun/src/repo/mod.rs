//! The on-disk layout and the std half of snapshots: `.speedrun/` holds
//! `objects/`, `refs/workspaces/<name>` and per-workspace caches;
//! `.workspaces/<name>/` are linked worktrees with a `.speedrun` pointer.
//! Snapshots are lazy, taken by the next command; `speedrun watch` only
//! tells that command which paths changed.

use crate::prelude::*;
mod byte_cursor;
mod cache_state;
mod checkout;
mod checkout_delta;
mod checkout_write;
mod clock;
mod handle;
mod heads;
mod init;
mod keys_under;
mod merge;
mod merge_conflict;
mod pending;
mod raw;
mod read_hint;
mod safe_path;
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
mod watch_scan;

pub(crate) use cache_state::*;
pub(crate) use clock::*;
pub(crate) use handle::*;
pub(crate) use heads::*;
pub(crate) use init::*;
pub(crate) use keys_under::*;
pub(crate) use merge::*;
pub(crate) use pending::*;
pub(crate) use read_hint::*;
pub(crate) use scan::*;
pub(crate) use scan_hash::*;
pub(crate) use snapshot_parts::*;
pub(crate) use stat_cache::StatEntry;
pub(crate) use stat_cache::*;
pub(crate) use store::*;
pub(crate) use store_read::*;
pub(crate) use store_write::*;
pub(crate) use walk::*;
pub(crate) use walk_level::*;
