//! The rules of LosOS Repos and its issue tracker: records, names, who may
//! do what, what git's output means and how a pull request is read. It takes
//! text and records and gives text and records back; the server, the
//! database and the calls to git are `backend/src/forge`.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod access;
pub mod accounts;
pub mod bitbucket;
pub mod commits;
pub mod events;
pub mod git;
pub mod github;
pub mod gitlab;
pub mod import;
pub mod issues;
pub mod matrix;
mod names;
pub mod outside;
pub mod owners;
pub mod paths;
pub mod pulls;
pub mod records;
pub mod repos;
pub mod reviewer;
pub mod rooms;
pub mod seed;
pub mod status;
pub mod store;
pub mod tracker;
pub mod wiki;
pub mod wire;
pub mod worktrees;

pub use names::{Longest, Names};
