//! The language server for the rules an administrator writes for passwords.
//! It takes one message of the Language Server Protocol at a time and gives
//! back the messages to send. What it knows of the language comes from
//! `losos-password-rules-core`, as in the admin pages' editor.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod document;
mod meanings;
mod message;
mod server;
#[cfg(test)]
mod tests;
mod wishes;

pub use meanings::Meanings;
pub use message::{Message, Refusal};
pub use server::Server;
