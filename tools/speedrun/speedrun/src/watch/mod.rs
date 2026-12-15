//! `speedrun watch`, the opt-in watcher: inotify on the worktree, and a
//! socket that tells a command which paths changed since its last run, so
//! a cold status stats those alone instead of every file.
//!
//! Files: `token` the wire format, `client` the asking side, `changes`
//! the watcher's record, `inotify_loop` its event thread, `serve` the socket.

mod changes;
mod client;
mod inotify_loop;
mod serve;
mod token;

pub(crate) use client::*;
pub(crate) use token::*;
