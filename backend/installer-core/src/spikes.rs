//! What counts as a spike of memory or processor use while the install
//! runs, and what is kept of one. The caller reads `/proc` once a second
//! and hands the text over.

mod limits;
mod meter;
mod process;
mod sampler;
mod tracker;

pub use limits::{Limits, Threshold};
pub use meter::Meter;
pub use process::{Process, Seen};
pub use sampler::Sampler;
pub use tracker::{Stretch, Tracker};

/// What the installer watches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resource {
    Memory,
    Processor,
}
