//! Who may call which route of lososd, as rules without a web server: who a
//! request comes from, what that caller reaches, how wrong tries are slowed
//! down and what the audit log says about each.
#![no_std]

extern crate alloc;

pub mod audit;
pub mod identity;
pub mod origin;
pub mod person;
pub mod plugin;
pub mod principal;
pub mod reach;
pub mod remote;
pub mod secret;
pub mod throttle;
pub mod turned;

#[cfg(test)]
mod tests;
