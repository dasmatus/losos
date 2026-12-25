//! The rules of `losos-ctl install` that touch nothing: the rows of the boot
//! screen, the ways to unlock the disk, the target file and the state a
//! browser watches. Everything that reads, runs or draws is in `backend/src`.

#![no_std]

extern crate alloc;

pub mod edge;
pub mod output;
pub mod screen;
pub mod target_file;
pub mod unlock;
pub mod watch;
