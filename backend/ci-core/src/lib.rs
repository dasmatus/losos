//! Mesh CI's rules: GitHub's expressions and filters, workflows and the jobs
//! they plan, and what a runner makes of a step. `losos_ctl::ci` does the I/O.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod artifact;
pub mod edge;
pub mod expr;
pub mod glob;
pub mod runner;
pub mod workflow;
