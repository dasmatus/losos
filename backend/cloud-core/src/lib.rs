//! LosOS Cloud's rules: names, dates, line edits, photo tags and note scans, without I/O.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod api;
pub mod caldav;
pub mod cloud_share;
pub mod collab;
pub mod commit;
pub mod dav;
pub mod mesh;
pub mod nc;
pub mod notes;
pub mod pdf;
pub mod photos;
pub mod preview;
pub mod search;
pub mod server;
pub mod util;
pub mod watch;
pub mod webcal;
pub mod xml;
