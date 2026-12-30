//! A local edge gateway looking after this box. The gateway an administrator
//! connected the box to manages it, with no switch in between: leaving the
//! gateway is what ends it. An official edge never manages a box, whatever it
//! asks, and neither does an edge outside the box's own network.

use alloc::string::String;
use losos_edge_path::{Edge, EdgePath, EdgeStatus, Source, Tier};

/// Why the edge in use may not manage the box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NotManageable {
    /// The box reaches no edge, or only through the configured one.
    #[error("this box is not joined to an edge on its own network")]
    NoLocalEdge,
    /// The edge in use was found on the LAN but its addresses are not on a
    /// network this box is attached to.
    #[error("the edge in use is not on this box's own network, so it may not manage the box")]
    OutsideNetwork,
    /// The edge in use is an official edge, not a local edge gateway.
    #[error("the edge in use is an official edge, and only a local edge gateway may manage a box")]
    OfficialEdge,
}

impl NotManageable {
    /// The word `GET /api/edge` answers with.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::NoLocalEdge => "noLocalEdge",
            Self::OutsideNetwork => "outsideNetwork",
            Self::OfficialEdge => "officialEdge",
        }
    }
}

/// The edge that may look after the box. It is checked on every call it
/// makes, so one whose name starts resolving elsewhere loses access with the
/// next scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Manager;

impl Manager {
    /// The edge in use, when it is a local edge gateway found on the LAN with
    /// its registrar and tunnel endpoint on one of this box's networks.
    ///
    /// # Errors
    /// What stands in the way.
    pub fn candidate(status: &EdgeStatus) -> Result<&EdgePath, NotManageable> {
        let path = status.path().as_ref().ok_or(NotManageable::NoLocalEdge)?;
        let edge = status
            .edges()
            .iter()
            .find(|edge| *edge.url() == *path.url())
            .ok_or(NotManageable::OutsideNetwork)?;
        if Self::is_official(edge) {
            return Err(NotManageable::OfficialEdge);
        }
        if path.source() != Source::Lan {
            return Err(NotManageable::NoLocalEdge);
        }
        if edge.on_network() {
            Ok(path)
        } else {
            Err(NotManageable::OutsideNetwork)
        }
    }

    /// Whether `edge` is an official one: it does not call itself a gateway,
    /// or it sits in an official cluster and calls itself one anyway. A local
    /// gateway that passed the passport checks is still a local gateway.
    fn is_official(edge: &Edge) -> bool {
        edge.tier() != Tier::Secondary || edge.official_cluster().is_some()
    }

    /// Whether the gateway the box joined (`managed_by`, its registrar URL)
    /// is the one it uses now, and may manage it.
    #[must_use]
    pub fn active(managed_by: Option<&str>, status: &EdgeStatus) -> bool {
        match (managed_by, Self::candidate(status)) {
            (Some(url), Ok(path)) => *path.url() == url,
            _ => false,
        }
    }

    /// The gateway in use, when an administrator picked it: it is one of
    /// `picked`, the registrar URLs they connected to or configured. One the
    /// box only found by itself is not joined, so a gateway that turns up on
    /// the network cannot take the box over.
    #[must_use]
    pub fn joined(picked: &[String], status: &EdgeStatus) -> Option<String> {
        let path = Self::candidate(status).ok()?;
        picked
            .iter()
            .any(|url| url.trim_end_matches('/') == path.url().trim_end_matches('/'))
            .then(|| path.url().clone())
    }
}
