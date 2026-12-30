//! Which edge gateway of this network the box asks for a Swarm, left where
//! `losos-swarm-gateway` (modules/docker/gateway-join.nix) reads it. A path
//! unit runs that one when the file changes.

use crate::edge::{EdgeStatus, Tier};
use std::path::PathBuf;

/// The file and what it says, on a box that shares with its network.
pub struct GatewayNote {
    file: Option<PathBuf>,
    kept: Option<String>,
}

impl GatewayNote {
    /// The note `LOSOS_SWARM_GATEWAY_NOTE` names; without it nothing is kept.
    #[must_use]
    pub fn from_env() -> Self {
        Self::at(std::env::var_os("LOSOS_SWARM_GATEWAY_NOTE").map(PathBuf::from))
    }

    pub(super) fn at(file: Option<PathBuf>) -> Self {
        Self { file, kept: None }
    }

    /// Keep what this scan found. A gateway that is away for a while stays
    /// noted: its Swarm waits for it too.
    pub fn keep(&mut self, status: &EdgeStatus) {
        let Some(file) = &self.file else { return };
        let found = Self::gateway(status).map(str::to_owned);
        let next = found.or_else(|| self.kept.clone()).unwrap_or_default();
        if self.kept.as_ref() == Some(&next) {
            return;
        }
        let new = file.with_extension("new");
        let line = format!("LOSOS_SWARM_GATEWAY_URL={next}\n");
        match std::fs::write(&new, line).and_then(|()| std::fs::rename(&new, file)) {
            Ok(()) => self.kept = Some(next),
            Err(e) => tracing::warn!(error = %e, "swarm: could not note the edge gateway"),
        }
    }

    /// The gateway the box uses, or else the first one of its network. An
    /// official edge is none: this kind of sharing never leaves the network.
    fn gateway(status: &EdgeStatus) -> Option<&str> {
        let used = status.path().as_ref().map(|path| path.url().as_str());
        let mut local = status
            .edges()
            .iter()
            .filter(|edge| edge.tier() == Tier::Secondary)
            .map(|edge| edge.url().as_str())
            .filter(|url| !url.contains(|c: char| c.is_whitespace() || c == '\'' || c == '"'));
        let first = local.clone().next();
        local.find(|url| Some(*url) == used).or(first)
    }
}
