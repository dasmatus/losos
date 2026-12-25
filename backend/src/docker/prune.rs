//! Clearing the dead entries [`SwarmNode::ghosts`] and
//! [`SwarmNode::refused_joins`] find. Only a manager can.

use super::{Daemon, Request, SwarmNode};
use chrono::Utc;

impl Daemon {
    /// Remove every ghost entry and every refused join; only a manager can.
    ///
    /// # Errors
    /// The engine refuses a demotion or a removal.
    pub fn prune_ghosts(&self) -> anyhow::Result<()> {
        let answer = self.ask(&Request::nodes())?;
        for ghost in SwarmNode::ghosts(&SwarmNode::all_of(&answer)) {
            self.remove_node(&ghost)?;
            tracing::info!("swarm: cleared a dead entry of {}", ghost.hostname());
        }
        for refused in SwarmNode::refused_joins(&answer, Utc::now()) {
            self.remove_node(&refused)?;
            tracing::info!("swarm: cleared the entry of a refused join");
        }
        Ok(())
    }

    /// Demote `node` when it is a manager, then remove it.
    fn remove_node(&self, node: &SwarmNode) -> anyhow::Result<()> {
        if *node.role() == "manager" {
            let current = self.ask(&Request::node(node.id()))?;
            self.ask(&Request::set_role(node.id(), &current, "worker")?)?;
        }
        self.ask(&Request::remove_node(node.id()))?;
        Ok(())
    }
}
