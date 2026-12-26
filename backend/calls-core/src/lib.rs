//! The rules of a call: who may start one and who may join, and the messages
//! between the page and the media server. `losos_ctl::calls` does the I/O.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod addresses;
pub mod calls;
pub mod guest_link;
pub mod ids;
pub mod joining;
pub mod late;
pub mod lost;
pub mod member;
pub mod moment;
pub mod person;
pub mod refusal;
pub mod relay;
pub mod rings;
pub mod rings_wire;
pub mod rooms;
pub mod seat;
pub mod sign;
pub mod stream;
pub mod tap;
pub mod tracks;
pub mod wire;
