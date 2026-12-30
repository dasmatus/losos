//! Who administers an edge gateway. Each admin has a name, a password and an
//! authenticator app; the gateway's manage key stays as the spare way in. No
//! files, clock or random source of its own: `edge/registrar` brings them.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod admins;
pub mod door;
pub mod next;
pub mod refusal;
mod session;

#[cfg(test)]
mod counted;
