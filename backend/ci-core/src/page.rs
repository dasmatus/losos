//! What Mesh CI's page and its runners ask of the service: who may see and
//! change what, which runs fill a page, and how long an asker waits.

mod asker;
mod denied;
mod runs;
mod wait;

pub use asker::{Asker, Rights};
pub use denied::Denied;
pub use runs::{RunsAsked, RunsPage};
pub use wait::{ClaimWait, JobId};
