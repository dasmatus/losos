//! What lososd asks a Docker daemon.

use super::{Swarm, SwarmJoin, SwarmNode};

/// One account's container engine. [`super::Daemon`] is the real one.
pub trait Engine {
    /// The engine's version, or an error when it does not answer.
    ///
    /// # Errors
    /// The socket refuses, or the answer is not Docker's.
    fn version(&self) -> anyhow::Result<String>;

    /// Where the engine stands in a Swarm.
    ///
    /// # Errors
    /// The socket refuses, or the answer is not Docker's.
    fn swarm(&self) -> anyhow::Result<Swarm>;

    /// Starts a Swarm with this engine as its first manager.
    ///
    /// # Errors
    /// The engine refuses, for one because it is in a Swarm already.
    fn swarm_init(&self, advertise: &str) -> anyhow::Result<()>;

    /// Joins the Swarm a [`SwarmJoin`] names.
    ///
    /// # Errors
    /// The engine refuses: a wrong token, or no manager answers.
    fn swarm_join(&self, join: &SwarmJoin, advertise: &str) -> anyhow::Result<()>;

    /// The nodes the Swarm has, as `/nodes` reports them.
    ///
    /// # Errors
    /// The socket refuses, or the answer is not Docker's.
    fn swarm_nodes(&self) -> anyhow::Result<Vec<SwarmNode>>;

    /// Joins a Swarm through the given managers with this join token.
    ///
    /// # Errors
    /// The engine refuses: a wrong token, or no manager answers.
    fn swarm_join_token(
        &self,
        managers: &[String],
        token: &str,
        advertise: &str,
    ) -> anyhow::Result<()>;

    /// How many services the Swarm runs; only a manager can say.
    ///
    /// # Errors
    /// The socket refuses, or this engine is no manager.
    fn swarm_services(&self) -> anyhow::Result<usize>;

    /// Leaves the Swarm, forced, so the last manager can leave too.
    ///
    /// # Errors
    /// The socket refuses.
    fn swarm_leave(&self) -> anyhow::Result<()>;
}
