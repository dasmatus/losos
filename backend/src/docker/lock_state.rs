//! What a pass of [`SwarmLock`](super::SwarmLock) finds, and how the log
//! says it.

/// Where a pass found the lock, or left it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockState {
    /// No manager here, so nothing to lock.
    Nothing,
    /// A manager whose Swarm locks, with the key sealed on this box.
    Locked,
    /// The daemon was locked and took the key.
    Opened,
    /// The daemon is locked and this box has no key that fits: its copy of
    /// the Swarm cannot be read again.
    Lost,
    /// The key fits, but Docker gave up on its Swarm: it needs a restart.
    Stopped,
    /// Restarts did not help so far: the daemon stays locked for a while.
    Waiting,
}

impl LockState {
    pub(super) fn said(self) -> &'static str {
        match self {
            Self::Nothing => "no manager runs here",
            Self::Locked => "the Swarm locks at rest and its key is sealed",
            Self::Opened => "unlocked the Swarm after a restart",
            Self::Lost => "the Swarm is locked and no key on this box opens it",
            Self::Stopped => "the other managers did not reach this one; restarting docker-mesh",
            Self::Waiting => {
                "the other managers did not reach this one; waiting before the next try"
            }
        }
    }
}
