//! Writing on each node of the mesh which enrolled box it is.

use super::machines::Keeper;
use crate::action::Action;
use crate::engine::{EngineError, Nodes as _};
use crate::machines::Hosts;

impl Keeper<'_> {
    /// Write each enrolled box's name on its own node, and on no other. A
    /// box whose node has no name gets no machine until a later pass.
    pub(super) async fn name(&self, hosts: &Hosts<'_>) {
        if let Err(why) = self.write_names(hosts).await {
            tracing::error!(target: Action::Market.target(), "naming the mesh's nodes: {why}");
        }
    }

    async fn write_names(&self, hosts: &Hosts<'_>) -> Result<(), EngineError> {
        let nodes = self.engine.nodes().await?;
        for (node, owner) in hosts.wrong(&nodes) {
            self.engine.label_node(node, Hosts::label(), owner).await?;
        }
        Ok(())
    }
}
