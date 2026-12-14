//! Three-way merge of trees, files and lines.
//!
//! Files: `outcome` is the entry point, `walk` and `entry` go
//! through the trees, `text` and `diff3` merge file contents.

mod diff3;
mod entry;
mod outcome;
mod text;
mod walk;

use diff3::*;
use entry::*;
pub use outcome::{merge_trees, MergeConflict, MergeOutcome};
use text::Lines;
pub use text::{has_conflict_markers, merge_text_with_markers};
use walk::*;
