//! Help while somebody writes a formula: a cell's in LosOS Sheets, or a
//! `TeX` one in a paper. What fits at a place, what a word is, what a
//! function takes, and what is wrong. The admin pages ask it as WebAssembly
//! (feature `web`) and `losos lsp` links it.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod keys;
mod sheet;
#[cfg(test)]
mod tests;
mod tex;
#[cfg(feature = "web")]
mod web;

pub use keys::Keys;
pub use sheet::{Sheet, Table};
pub use tex::{Tex, TexFile};
