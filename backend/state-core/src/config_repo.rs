//! The box's configuration as a Git repository.
//!
//! The box rebuilds from a repository of its own. It syncs with one on LosOS
//! Repos the owner can push to, and follows the published tree by new commits
//! on its own branch, never by a merge: the two share no history.

mod answer;
mod changed;
mod follow;
mod git_op;
mod names;
mod repo;
mod report;
mod sync;

pub use answer::{Answer, NotUp};
pub use changed::{ChangedPath, Changes, Taken};
pub use follow::{ChannelBase, FollowMark, FollowPlan, Upstream};
pub use git_op::GitOp;
pub use names::{AppRepo, BoxFile, Identity, RepoDefault};
pub use repo::{RepoConfig, RepoSettings};
pub use report::{Head, LogEntry, SyncReport};
pub use sync::SyncPlan;

#[cfg(test)]
mod tests;
