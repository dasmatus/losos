//! The rules of LosOS Chat, of moderation and of the apps that sign in
//! with a token of LosOS Login's, with no I/O: lososd (`backend/src/chat*`,
//! `companion.rs`, `moderation.rs`) reads the files and the clock, asks the
//! servers and calls these.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod chat;
pub mod chat_gifs;
pub mod companion;
pub mod moderation;
pub mod room_id;
