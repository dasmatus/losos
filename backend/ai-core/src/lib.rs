//! The rules of LosOS's AI features with no I/O: the switches,
//! Build with AI and LosOS Tag. Times, ids, an environment value and a
//! file's text are arguments; `backend/src` keeps the sockets, files,
//! locks and clocks.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod ai;
pub mod builder;
pub mod tag;

pub use losos_ai_guard::writing;
