//! Mesh CI: GitHub Actions workflows run on the boxes of a mesh.
//!
//! A build service: LosOS Repos tells `losos-ci` about pushes. It reads the
//! commit's `.github/workflows/*.yml`, plans the jobs a push or the Run
//! button starts and hands each one to the edge's queue, where any box of
//! the mesh that lends its runner may take it. Checks are not its job:
//! `speedrun check` gates a push in LosOS Repos, so Mesh CI posts no
//! commit statuses. The service exists only on a box that shares and has
//! joined a mesh (`lososInternal.sharedSide`).
//!
//! * [`expr`]: the `${{ }}` expression language.
//! * [`glob`]: the branch and tag filters.
//! * [`workflow`]: parsing, triggers, the matrix and job planning.
//! * [`db`]: runs and jobs. [`net`]: the edge and LosOS Repos.
//! * [`dispatch`]: from an event to runs and jobs.

pub mod api;
pub mod artifacts;
pub mod db;
pub mod dispatch;
pub mod expr;
pub mod glob;
pub mod net;
pub mod runner;
pub mod workflow;

pub use dispatch::MAX_ARCHIVE_BYTES;

/// Whether `s` is a full commit id.
pub(crate) fn is_sha(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}
