//! What the dispatcher decides: which events count, where a job runs and
//! when, what the jobs of a run come to, and when one is given up. Rows,
//! files, clocks and the edge are `losos_ctl::ci::dispatch`'s.

mod cap;
mod desktop;
mod end;
mod handover;
mod incoming;
mod lend;
mod placement;
mod round;
mod run_jobs;
mod stored;
#[cfg(test)]
mod tests;
mod window;

pub use cap::Cap;
pub use desktop::DesktopWait;
pub use end::Standing;
pub use handover::Handover;
pub use incoming::Incoming;
pub use lend::Lend;
pub use placement::{Placement, Stop};
pub use round::Round;
pub use run_jobs::{JobRow, RunJobs};
pub use stored::StoredEvent;
pub use window::Window;
