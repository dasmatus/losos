//! What a Swarm's managers keep true of every node a box offers for
//! ([`NodeWish`]), and what this engine says of its own node.

use super::{Daemon, NodeWish, Request};
use losos_docker_core::NodeFacts;

impl Daemon {
    /// This engine's node id in its Swarm and whether it starts containers
    /// in KVM, from `/info`.
    ///
    /// # Errors
    /// The socket refuses.
    pub fn node_facts(&self) -> anyhow::Result<NodeFacts> {
        Ok(NodeFacts::read(&self.ask(&Request::info())?))
    }

    /// Bring every node a wish names in line with it; only a manager can.
    /// A node this Swarm does not have is skipped.
    ///
    /// # Errors
    /// The engine refuses an update.
    pub fn tend(&self, wishes: &[NodeWish]) -> anyhow::Result<()> {
        for wish in wishes {
            let Ok(current) = self.ask(&Request::node(wish.node())) else {
                continue;
            };
            if !wish.is_for(&current) {
                tracing::debug!("swarm: {} asks for a node that is not its", wish.owner());
                continue;
            }
            let Some(spec) = wish.apply(&current["Spec"]) else {
                continue;
            };
            self.ask(&Request::update_node(wish.node(), &current, spec)?)?;
            let host = current["Description"]["Hostname"].as_str().unwrap_or("?");
            tracing::info!("swarm: {host} is now {}", wish.availability());
        }
        Ok(())
    }

    /// How many Swarm tasks run on this engine right now.
    ///
    /// # Errors
    /// The socket refuses.
    pub fn tasks_here(&self) -> anyhow::Result<usize> {
        let running = self.ask(&Request::tasks_here())?;
        Ok(running.as_array().map_or(0, Vec::len))
    }
}
