//! A run and its jobs, as Mesh CI keeps them and as the admin pages read them.

mod job;
mod run;

pub use job::{Job, NewJob};
pub use run::{NewRun, Run};
