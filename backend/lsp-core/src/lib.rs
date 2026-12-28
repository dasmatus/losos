//! The language server for the code people write on a box. It takes one
//! message of the Language Server Protocol at a time and gives back the
//! messages to send. What it says of a text comes from the text's
//! `losos_editor_core::Language`, as in the admin pages' editor.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod document;
mod host;
mod message;
mod server;
#[cfg(test)]
mod tests;
mod wishes;

pub use host::Host;
pub use message::{Message, Refusal};
pub use server::Server;
