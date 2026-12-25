//! What keeping the Swarm locked at rest finds, how the log says it, and how
//! long until the next look.

use core::time::Duration;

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
    /// The log's words for it.
    #[must_use]
    pub fn said(self) -> &'static str {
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

    /// The time to the next look: short for a restarted manager, longer when
    /// each try would lock the Swarm for a moment with no key sealed
    /// (`refused`: the last one had to turn autolock off again).
    #[must_use]
    pub fn rest(refused: bool) -> Duration {
        Duration::from_secs(if refused { 60 } else { 5 })
    }
}

/// What a locked engine said to a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unlocking {
    /// The key fits; the engine is coming back into its Swarm.
    Opened,
    /// The key is not this Swarm's.
    WrongKey,
    /// The key fits, but the Swarm's managers could not reach this one, so
    /// Docker stopped its Swarm part. Only a restart starts it again.
    Stopped,
}

impl From<Unlocking> for LockState {
    fn from(said: Unlocking) -> Self {
        match said {
            Unlocking::Opened => Self::Opened,
            Unlocking::WrongKey => Self::Lost,
            Unlocking::Stopped => Self::Stopped,
        }
    }
}
