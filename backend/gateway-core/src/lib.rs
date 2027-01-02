//! Who administers an edge gateway. Each admin has a name, a password and an
//! authenticator app; the gateway's manage key stays as the spare way in. They
//! look after the people of every box joined to it ([`roster`]) and let new
//! PCs install over the network ([`installs`]). No files, clock or random source of its own: `edge/registrar` brings them.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod admins;
pub mod asks;
pub mod door;
pub mod first_time;
pub mod installs;
pub mod next;
pub mod refusal;
pub mod roster;
mod session;

#[cfg(test)]
mod counted;
