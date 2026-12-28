//! Promoting the workers [`Voter::to_promote`] picks, so the Swarm keeps
//! three managers.

use super::{Daemon, NodeWish, Request};
use losos_docker_core::Voter;

impl Daemon {
    /// Promote workers until the Swarm has the managers it wants, when `own`
    /// is its leader.
    ///
    /// # Errors
    /// The socket refuses, or the engine refuses a promotion.
    pub fn keep_managers(&self, own: Option<&str>, wishes: &[NodeWish]) -> anyhow::Result<()> {
        let nodes = Voter::all_of(&self.ask(&Request::nodes())?);
        if !Voter::is_led_by(&nodes, own) {
            return Ok(());
        }
        for worker in Voter::to_promote(&nodes, wishes) {
            let current = self.ask(&Request::node(worker.id()))?;
            // Paused, drained or gone since the list was read.
            if !Voter::read(&current).fit() {
                continue;
            }
            self.ask(&Request::set_role(worker.id(), &current, "manager")?)?;
            tracing::info!("swarm: promoted {} to a manager", worker.hostname());
        }
        Ok(())
    }
}
