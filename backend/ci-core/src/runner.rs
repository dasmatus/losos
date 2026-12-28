//! What a runner makes of a job: the container documents it hands to pm,
//! the script and environment of each step, what a step says back, and the
//! outcome. Files, processes and clocks are `losos_ctl::ci::runner`'s.

pub mod action;
pub mod agent;
pub mod builtin;
pub mod commands;
pub mod compose;
pub mod contexts;
pub mod daemon;
pub mod hashing;
pub mod lines;
pub mod nix_build;
pub mod options;
pub mod outcome;
pub mod podman;
pub mod recipe;
pub mod reference;
pub mod sandbox;
pub mod shell;
pub mod step;
pub mod transfer;
pub mod work;
