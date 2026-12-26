//! The rules behind `losos-access`: tokens, the sealed call and a gateway's
//! checks, with no `OpenPGP`, no files and no clock. Time and random numbers
//! are arguments. The wire contract is `docs/terminal-access.md`.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod client;
pub mod envelope;
pub mod gateway;
pub mod path;
pub mod tokens;
