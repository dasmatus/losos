//! The box's own NixOS configuration as a repository on LosOS Repos.
//!
//! `/etc/nixos` is a Git repository the box commits every change to and keeps
//! in step with one on its own LosOS Repos. The rules are `losos-state-core`'s;
//! here are the settings, the clock, the API's requests and the sync thread.

mod env;
mod git_op;
mod git_reply;

pub(crate) use env::ConfigEnv;
pub use git_op::GitOp;
pub(crate) use git_reply::GitReply;
pub use losos_state_core::config_repo::{
    Answer, BoxFile, ChangedPath, Changes, ChannelBase, FollowMark, FollowPlan, Head, Identity,
    LogEntry, NotUp, RepoConfig, RepoDefault, SyncPlan, SyncReport, Taken, Upstream,
};

/// The current time, RFC 3339 to the second.
pub(crate) fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// A sync's report, stamped with the time it is made.
pub(crate) struct Stamped;

impl Stamped {
    pub(crate) fn report(state: losos_states::State, detail: impl Into<String>) -> SyncReport {
        SyncReport::new(state, detail, now())
    }
}

// ── The reconciler ──────────────────────────────────────────────────────────

/// How long after start the first sync runs. LosOS Repos may still be
/// starting, and a daemon restarted by a rebuild has no reason to hurry.
pub const FIRST_SYNC_AFTER: std::time::Duration = std::time::Duration::from_secs(20);
/// The gap between syncs. A push from a clone is picked up within this.
pub const SYNC_EVERY: std::time::Duration = std::time::Duration::from_secs(30);

static NUDGED: std::sync::Mutex<bool> = std::sync::Mutex::new(false);
static WAKE: std::sync::Condvar = std::sync::Condvar::new();

/// Run the next sync now rather than at the end of the wait: a saved app
/// reaches LosOS Repos in a second, not half a minute.
pub fn nudge() {
    let mut nudged = NUDGED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    *nudged = true;
    WAKE.notify_all();
}

fn wait_for_nudge(at_most: std::time::Duration) {
    let nudged = NUDGED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (mut nudged, _) = WAKE
        .wait_timeout_while(nudged, at_most, |n| !*n)
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    *nudged = false;
}

/// Keep `/etc/nixos` in step with LosOS Repos for the life of the daemon.
///
/// One detached thread, running [`crate::losos::sync::Sync`] and then
/// [`crate::user_apps::cmd_sync`] every [`SYNC_EVERY`], or sooner after a [`nudge`]. Nothing is started when no repository is
/// configured: a box with LosOS Repos off commits locally and that is all.
/// Every outcome is a report the History pane reads, so the thread itself
/// never has anything to say beyond a debug line.
pub fn start_reconciler(backend: &crate::io_backend::IoLosos) {
    if ConfigEnv::repo().is_none() && crate::autoprovision::MeshEnv::read().is_none() {
        tracing::info!("no repository is configured; not syncing");
        return;
    }
    let backend = backend.clone();
    let spawned = std::thread::Builder::new()
        .name("lososd-config".into())
        .spawn(move || {
            std::thread::sleep(FIRST_SYNC_AFTER);
            loop {
                // The box's own repository, when the LosOS Repos half is on.
                if ConfigEnv::repo().is_some() {
                    match backend.sync_config() {
                        Ok(doc) => tracing::debug!(
                            state = doc["sync"]["state"].as_str().unwrap_or(""),
                            "configuration sync"
                        ),
                        Err(e) => tracing::warn!(error = ?e, "configuration sync could not run"),
                    }
                }
                // The mesh's mirror, when autoprovision keeps them in step.
                if crate::autoprovision::MeshEnv::read().is_some() {
                    match backend.serialized(crate::losos::cmd_mesh_sync) {
                        Ok(doc) => tracing::debug!(
                            state = doc["sync"]["state"].as_str().unwrap_or(""),
                            "mesh sync"
                        ),
                        Err(e) => tracing::warn!(error = ?e, "the mesh sync could not run"),
                    }
                }
                // The owner's apps, each in a repository of its own
                // (crate::app_repo), ride the same thread.
                if let Err(e) = backend.serialized(crate::user_apps::cmd_sync) {
                    tracing::warn!(error = ?e, "the apps' repositories could not be synced");
                }
                wait_for_nudge(SYNC_EVERY);
            }
        });
    if let Err(e) = spawned {
        tracing::error!(error = ?e, "could not start the configuration sync thread");
    }
}
