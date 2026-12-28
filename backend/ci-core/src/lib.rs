//! Mesh CI's rules: GitHub's expressions and filters, workflows and the jobs
//! they plan, which run where and how they end, and what a runner makes of a
//! step, and what the admin pages may see and change. `losos_ctl::ci` does the
//! I/O.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod artifact;
pub mod dispatch;
pub mod edge;
pub mod expr;
pub mod glob;
pub mod page;
pub mod record;
pub mod runner;
pub mod workflow;
