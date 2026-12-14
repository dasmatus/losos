//! The heavy artifact cache.
//!
//! Three layers, all inside the repo's own `.speedrun/` (ignored by
//! snapshots, shared by every workspace):
//!
//! * **Check cache** (in `checkrun`): green results keyed by the
//!   exact blob ids they covered, plus tool versions — a rerun on
//!   unchanged inputs replays the output instead of re-running.
//! * **Cargo target dirs** (in `checkrun`): one persistent
//!   `CARGO_TARGET_DIR` per package, so compiled dependencies
//!   survive across runs, workspaces and checkouts; `sccache` is
//!   used as `RUSTC_WRAPPER` when present.
//! * **Generic artifact cache** (here): any directory —
//!   `node_modules`, a build tree, a venv — stored as a tree in the
//!   chunked object store under a caller-supplied key, pinned by a
//!   ref so `gc` keeps it. Identical contents dedup at chunk level
//!   for free, which is most of the point of speedrun's store.
//!
//! Keys are the caller's responsibility in the generic layer and
//! mechanical in the check layer. `cache key` hashes files or stdin
//! so a script can key on a lockfile: `cache put nm --key
//! "$(speedrun cache key bun.lock)" node_modules`.

//! Files: `keys` names artifacts, `put` and `get` move them in and
//! out, `report` lists them, `prune` drops what expired.

mod get;
mod keys;
mod prune;
mod put;
mod report;

pub use get::get;
pub use keys::{artifact_trees, key_from_files};

pub use prune::prune;
pub use put::put;
pub use report::{list, stats};
