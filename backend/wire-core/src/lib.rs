//! What lososd's web API reads and answers, as rules without a web server:
//! the fields of a request, the answer a failed command becomes, and how an
//! answer of the edge or of the box's own route is passed on.
#![no_std]

extern crate alloc;

pub mod answer;
pub mod field;
pub mod loopback;
pub mod refusal;
pub mod upload;

#[cfg(test)]
mod tests;
