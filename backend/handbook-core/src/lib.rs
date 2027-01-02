//! Which parts of the box's handbook answer a question. The handbook's build
//! cuts it into short passages with their addresses, and this crate picks the
//! few a small language model should read before it answers.
#![no_std]

extern crate alloc;

mod book;
mod found;
mod language;
mod question;
mod rank;

pub use book::Handbook;
pub use found::{Found, Part};
pub use language::Language;
