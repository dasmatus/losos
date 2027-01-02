//! The rules of `losos-ctl install` that touch nothing: the rows of the boot
//! screen, the ways to unlock the disk, the target file and the state a
//! browser watches. Everything that reads, runs or draws is in `backend/src`.

#![no_std]

extern crate alloc;

pub mod blank;
pub mod carried;
pub mod clone;
pub mod command_line;
pub mod drive_list;
pub mod edge;
pub mod edge_request;
pub mod firmware;
pub mod gpg_file;
pub mod keystroke;
pub mod medium;
pub mod mesh;
pub mod models;
pub mod output;
pub mod report;
pub mod screen;
pub mod secure_boot;
pub mod spikes;
pub mod target_file;
pub mod unlock;
pub mod watch;
