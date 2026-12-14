//! Properties of the speedrun binary, driven through its command line
//! in throwaway directories: workspaces and merges, sync, conflicts,
//! checks, the artifact cache and git interop. Every case spawns real
//! processes, so the run counts are small.

mod checks;
mod common;
mod git;
mod pulls;
mod push_git;
mod snapshots;
mod sync;
mod workspaces;
