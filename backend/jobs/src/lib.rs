//! Run-once jobs on a Docker Swarm, as data. [`Ask`] is what a person
//! requests and [`Rules`] what the operator allows; [`Place`] makes the
//! service, [`Seen`] and [`Logs`] read it back, and [`Record`] says what to
//! do next. Nothing here does I/O.
#![no_std]

extern crate alloc;

mod ask;
mod logs;
mod record;
mod service;
mod state;

pub use ask::{Ask, Refusal, Rules};
pub use logs::Logs;
pub use record::{Next, Outcome, Record};
pub use service::Place;
pub use state::{Seen, State};
