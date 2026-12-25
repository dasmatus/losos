//! The sync with LosOS Repos: who has to move.

/// What one look at the local and remote branch heads calls for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncPlan {
    /// Same commit on both sides, or nothing committed locally yet.
    Nothing,
    /// The box is ahead (or the remote branch does not exist): push.
    Push,
    /// The remote is ahead and the box's head is in its history: take it.
    FastForward,
    /// Both moved. Nobody is merged on an appliance with no shell; say so.
    Diverged,
}

impl SyncPlan {
    /// Decide from the two heads and the two ancestry questions, which
    /// matter only when the heads differ.
    ///
    /// `local_in_remote` is "is the local head an ancestor of the remote
    /// head"; `remote_in_local` the reverse.
    #[must_use]
    pub fn decide(
        local: Option<&str>,
        remote: Option<&str>,
        local_in_remote: bool,
        remote_in_local: bool,
    ) -> Self {
        match (local, remote) {
            (None, _) => SyncPlan::Nothing,
            (Some(_), None) => SyncPlan::Push,
            (Some(ours), Some(theirs)) if ours == theirs => SyncPlan::Nothing,
            _ if remote_in_local => SyncPlan::Push,
            _ if local_in_remote => SyncPlan::FastForward,
            _ => SyncPlan::Diverged,
        }
    }
}
