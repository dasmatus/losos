//! The files of a session on this machine: what is there, what changed, and
//! how a change goes out and comes in.

mod known;
mod part;
mod place;
mod spot;
mod sync;
mod watch;

#[cfg(test)]
mod tests;

pub(crate) use sync::{Sending, Sync, Todo};
