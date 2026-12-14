//! Trees: a flat file map to nested tree objects and back, in-place
//! edits, and the paths that differ between two trees.
//!
//! Files: `build` makes trees, `apply` edits one, `flatten` reads
//! one back, `changes` and `diff` compare two.

use alloc::{collections::BTreeMap, string::String};

use crate::ObjectId;

/// A flat working-tree snapshot: slash-separated relative path to
/// `(mode, blob id)`. This is the only shape the snapshot, merge and
/// checkout code moves around; nested trees exist only in the store.
pub type FileMap = BTreeMap<String, (u32, ObjectId)>;

mod apply;
mod build;
mod changes;
mod diff;
mod flatten;

pub use apply::apply_changes;
pub use build::{build_tree, root_tree_id, tree_objects};
use changes::*;
pub use changes::{changed_paths, ChangeKind, PathChange};
use diff::*;
pub use flatten::{flatten, flatten_root};
