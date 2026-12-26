//! Help while somebody writes the values of a box: its Nix settings
//! (`modules/overrides.nix`), a JSON file, or the shell command of a job.
//! The code editors of the admin pages ask it as WebAssembly (feature `web`)
//! and `losos lsp` links it.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod json;
mod keys;
mod nix;
mod shell;
#[cfg(test)]
mod tests;
#[cfg(feature = "web")]
mod web;

pub use json::JsonFile;
pub use keys::Keys;
pub use nix::{NixFile, Reach};
pub use shell::Command;
