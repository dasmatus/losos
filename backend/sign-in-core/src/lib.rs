//! LosOS Login's rules without I/O. `backend/src/signon` serves them over
//! HTTP, keeps sessions and factors in its database, and brings the clock,
//! the random bytes and ring ([`crypto`]).
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod approval;
pub mod audit;
pub mod cookie;
pub mod lifetime;
pub mod oauth;
pub mod page;
pub mod redirect;
pub mod request_path;
pub mod rules;
pub mod standing;
pub mod throttle;
pub mod token;

#[cfg(test)]
mod counting_random;
#[cfg(test)]
mod standing_tests;
#[cfg(test)]
mod throttle_tests;

pub mod crypto;
pub mod factor;
pub mod passkey;
