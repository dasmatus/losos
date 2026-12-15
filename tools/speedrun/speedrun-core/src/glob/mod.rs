//! Glob and ignore-file patterns.
//!
//! Files: `pattern` matches one pattern, `ignore` holds a compiled
//! rule set.

mod ignore;
mod pattern;

pub use ignore::*;
pub use pattern::*;
