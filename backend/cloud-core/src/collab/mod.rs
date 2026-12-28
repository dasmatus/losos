//! The rules of editing a text file together: who may do what, how large a
//! document and a message may be, whose cursor is whose, and the edits that
//! bring a version written elsewhere into an open document. The Yjs
//! documents, the store and the sockets are the caller's.

mod access;
mod diff;
#[cfg(test)]
mod diff_tests;
mod file;
mod key;
mod presence;
#[cfg(test)]
mod tests;

pub use access::{Access, Limit, PeerId, Perm, Refused};
pub use diff::Edit;
pub use file::{FileId, FileInfo, Unopenable};
pub use key::DocKey;
pub use presence::{Cursor, Presence};
