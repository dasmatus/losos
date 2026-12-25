//! Apps as data: a Compose file shaped for this box, the Swarm stack it becomes, an app's name, port and record, and what its repository holds.
//! Nothing here does I/O.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod app_repo;
pub mod apps;
pub mod compose;
mod run_as;

pub use run_as::RunAs;
