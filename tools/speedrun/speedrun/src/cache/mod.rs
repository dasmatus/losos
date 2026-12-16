//! The artifact cache in `.speedrun/`: any folder (`node_modules`, a venv)
//! stored as a tree under a caller's key and pinned by a ref so `gc` keeps
//! it; equal content dedups by chunk. Key a lockfile with `cache key`.
//! Files: `keys` names artifacts, `put` and `get` move them in and
//! out, `report` lists them, `prune` drops what expired.

//! Files: `keys` names artifacts, `put` and `get` move them in and
//! out, `report` lists them, `prune` drops what expired.

mod get;
mod keys;
mod prune;
mod put;
mod report;

pub(crate) use keys::*;
