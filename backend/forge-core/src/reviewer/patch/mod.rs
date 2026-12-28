//! A file's unified diff, read into lines that know their place in the new
//! file, and cut into pieces small enough for the model.

// The model is shown each piece with the new file's line numbers in front
// of the lines that are there, so what it answers names a line the pull
// request's head has. Removed lines are shown without a number: the model
// sees what went, and cannot point at it.

mod file;
mod file_kind;
mod hunk;
mod piece;

pub use file::File;
pub(super) use file_kind::FileKind;
pub(super) use hunk::{Hunk, Kind, Line};
pub(super) use piece::Piece;

#[cfg(test)]
mod tests;
