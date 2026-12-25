//! Leaving a Swarm for good. Docker can hang while it leaves: swarmkit's
//! `Manager.Stop` holds the manager's lock while it waits for the open
//! requests, and one that reads a network waits for that same lock. The
//! daemon is then in no Swarm and out of none until it starts again.

use super::{Daemon, Engine as _};

impl Daemon {
    /// Leave the Swarm, or restart docker-mesh when it hangs. It comes back
    /// in the Swarm it was leaving, so the caller has to leave again.
    ///
    /// # Errors
    /// The daemon did not leave, whether it was restarted or not.
    pub fn leave_mesh(&self) -> anyhow::Result<()> {
        self.leave_or(Self::restart_mesh)
    }

    /// Leave, and call `restart` on a daemon that runs but could not leave.
    pub(super) fn leave_or(
        &self,
        restart: impl FnOnce(&Self) -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        let Err(stuck) = self.swarm_leave() else {
            return Ok(());
        };
        if self.version().is_err() {
            return Err(stuck);
        }
        restart(self)?;
        Err(stuck.context("docker-mesh hung while it left its Swarm and was restarted"))
    }
}
