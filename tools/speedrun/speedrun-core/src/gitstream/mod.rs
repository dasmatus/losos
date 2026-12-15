//! The part of `git fast-export` speedrun needs: blobs, commits (marks,
//! parents, authors, file lines), resets and the noise around them. Bytes
//! in, items out, tested without git. Renames, copies and tags are refused
//! rather than misparsed.

//!
//! Files: `items` is what a stream holds, `stream` parses one,
//! `commands` and `fields` are the grammar, `cursor` the read
//! position, `quote` git's path quoting.

use crate::prelude::*;
mod commands;
mod cursor;
mod fields;
mod items;
mod quote;
mod stream;

use cursor::Cursor;
use fields::StreamFields;
pub use items::*;
pub use quote::*;
pub use stream::*;
