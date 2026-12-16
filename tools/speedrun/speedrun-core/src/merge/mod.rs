//! Three-way merge of trees, files and lines.
//!
//! Files: `outcome` is the entry point, `walk` and `entry` go
//! through the trees, `text` and `diff3` merge file contents.

use crate::prelude::*;
mod diff3;
mod entry;
mod outcome;
mod text;
mod walk;

use diff3::{Diff3, Edit};
use entry::MergeEntries;
pub use outcome::*;
use text::Lines;
pub use text::*;
use walk::MergeWalk;
