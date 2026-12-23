//! The synced folder in Windows' File Explorer: its own entry in the
//! sidebar, a mark on every file that is the same on the box, and **Free up
//! space**, which leaves a file on the box until it is opened.

mod answers;
mod root;

pub(super) use root::Explorer;
