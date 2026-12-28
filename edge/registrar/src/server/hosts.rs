//! Writing on each node of the mesh which enrolled box it is.

use crate::action::Action;
use crate::engine::{EngineError, Nodes, Socket};
use crate::machines::Hosts;

impl Hosts<'_> {
    /// Write each enrolled box's name on its own node, and on no other. A
    /// box whose node has no name is given nothing until a later pass.
    pub(super) async fn write_on(&self, engine: &Socket) {
        if let Err(why) = self.write_names(engine).await {
            tracing::error!(target: Action::Market.target(), "naming the mesh's nodes: {why}");
        }
    }

    async fn write_names(&self, engine: &impl Nodes) -> Result<(), EngineError> {
        let nodes = engine.nodes().await?;
        for (node, owner) in self.wrong(&nodes) {
            engine.label_node(node, Self::label(), owner).await?;
        }
        Ok(())
    }
}
