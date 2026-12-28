//! A folder of Markdown files read as a vault, the way Obsidian reads one:
//! what each note says about itself, what a vault lists, and the search
//! through its notes. The files themselves are read by the caller.

mod front_matter;
mod line;
pub mod scan;
#[cfg(test)]
mod scan_tests;
mod search;
#[cfg(test)]
mod tests;
mod vault;

pub use search::{Hit, Search};
pub use vault::{Attachment, Note, NoteKind, Vault};
