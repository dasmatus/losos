//! Jobs the owner runs on their own boxes: a container that starts once on
//! one box of the Swarm the boxes form, with no edge and no market. The
//! rules and the records are `losos_jobs`, the edge's rented jobs run by the
//! same ones (`edge/registrar/src/server/jobs.rs`).

mod asks;
mod daemon;
mod engine;
mod pass;
mod store;
#[cfg(test)]
mod tests;

pub use asks::JobError;
pub use engine::JobEngine;
pub use losos_jobs::JobBox;
pub use pass::Jobs;
pub use store::Store;
