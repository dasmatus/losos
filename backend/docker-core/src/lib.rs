//! The Docker Swarm rules: who joins, who manages, what a node is offered for, when the lock turns and what is pruned.
//! Nothing here does I/O.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

mod account;
mod gateway;
mod lock_state;
mod node;
mod offer;
mod overlay;
mod promote;
mod prune;
mod reply;
mod request;
mod shown;
mod status;
mod step;
mod swarm;
mod tend;
mod tries;

pub use account::Account;
pub use gateway::Gateway;
pub use lock_state::{LockState, Unlocking};
pub use node::{NodeFacts, SwarmNode};
pub use offer::Offer;
pub use overlay::Overlay;
pub use promote::Voter;
pub use reply::{Missing, Refused, Reply};
pub use request::Request;
pub use status::SwarmStatus;
pub use step::Step;
pub use swarm::{JoinError, Swarm, SwarmJoin};
pub use tend::NodeWish;
pub use tries::Tries;

#[cfg(test)]
mod tests;
