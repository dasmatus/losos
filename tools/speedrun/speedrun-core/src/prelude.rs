//! The extension traits that make the core's operations methods:
//! `use speedrun_core::prelude::*;` brings every one into scope.

pub use crate::chunk::Chunking;
pub use crate::diff::{Binary, TextDiff};
pub use crate::gitstream::{ParseGitStream, PathQuoting};
pub use crate::glob::Glob;
pub use crate::hash::Hex;
pub use crate::merge::MergeTrees;
pub use crate::merge::TextMerge;
pub use crate::names::NameSet;
pub use crate::object::Mode;
pub use crate::store::{Objects, Store};
pub use crate::sync::{History, Reach, TransferPlan};
pub use crate::tree::FileMapTree;
pub use crate::tree::{ApplyChanges, BuildTree, ChangedPaths, FlattenTree};
