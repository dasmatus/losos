//! Properties of the speedrun binary, driven through its command line
//! in throwaway directories: workspaces and merges, sync, conflicts,
//! checks, the artifact cache and git interop. Every case spawns real
//! processes, so the run counts are small.

#![forbid(unsafe_code)]
mod bundle;
mod checks;
mod common;
mod git;
mod hints;
mod hostile_trees;
mod mirror;
mod pulls;
mod push_git;
mod snapshots;
mod sync;
mod watch;
mod workspaces;
