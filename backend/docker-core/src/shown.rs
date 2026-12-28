//! How the values that may carry a Swarm's keys look in a log or a panic:
//! a join token and the unlock key never show.

use crate::{Reply, Request, SwarmJoin, SwarmStatus};
use core::fmt::{Debug, Formatter, Result};

impl Debug for Request {
    fn fmt(&self, out: &mut Formatter<'_>) -> Result {
        out.debug_struct("Request")
            .field("method", &self.method())
            .field("path", self.path())
            .finish_non_exhaustive()
    }
}

impl Debug for Reply {
    fn fmt(&self, out: &mut Formatter<'_>) -> Result {
        out.debug_struct("Reply")
            .field("status", &self.status())
            .finish_non_exhaustive()
    }
}

impl Debug for SwarmJoin {
    fn fmt(&self, out: &mut Formatter<'_>) -> Result {
        out.debug_struct("SwarmJoin")
            .field("managers", self.managers())
            .finish_non_exhaustive()
    }
}

impl Debug for SwarmStatus {
    fn fmt(&self, out: &mut Formatter<'_>) -> Result {
        out.debug_struct("SwarmStatus")
            .field("available", &self.available())
            .field("state", self.state())
            .field("cluster", self.cluster())
            .field("managers", self.managers())
            .field("nodes", self.nodes())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
