//! A parser for the subset of `git fast-export` that backward
//! compatibility needs: blobs, commits with marks, parents, authors
//! and filemodify/delete lines, resets, and the progress/feature
//! noise around them. Pure bytes in, structured items out — the CLI
//! runs `git fast-export` and applies the items to the store, so the
//! format rules are tested here without git installed.
//!
//! Renames, copies and tags are rejected rather than misparsed:
//! importing them silently wrong would be worse than refusing.

//!
//! Files: `items` is what a stream holds, `stream` parses one,
//! `commands` and `fields` are the grammar, `cursor` the read
//! position, `quote` git's path quoting.

mod commands;
mod cursor;
mod fields;
mod items;
mod quote;
mod stream;

use commands::*;
use cursor::*;
use fields::*;
pub use items::{ExportItem, GitChange, Ident};
pub use quote::{quote_path, unquote_path};
pub use stream::{parse, StreamParser};
