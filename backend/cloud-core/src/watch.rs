//! Changes made to the files on disk by something other than the cloud:
//! which folder a change is in, what it asks for, and when to scan.

mod pending;
mod spot;

pub use pending::{Pause, Pending};
pub use spot::{Heard, Spot};
