//! A company's own edge looking after this box. A local edge's web page can
//! change this box's settings only once the owner switched it on for that
//! edge, and lososd lets it use the sections in `sections.json`'s `edge` list
//! and nothing else.

use losos_edge_path::{EdgePath, EdgeStatus, Source};

/// Why the switch could not be turned on. Rendered as a 409.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NotManageable {
    /// The box reaches no edge, or only through the configured one.
    #[error("this box is not joined to an edge on its own network")]
    NoLocalEdge,
    /// The edge in use was found on the LAN but its addresses are not on a
    /// network this box is attached to.
    #[error("the edge in use is not on this box's own network, so it may not manage the box")]
    OutsideNetwork,
}

/// The edge that may look after the box. It is checked on every call it
/// makes, so one whose name starts resolving elsewhere loses access with the
/// next scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Manager;

impl Manager {
    /// The edge in use, when it was found on the LAN and its registrar and
    /// tunnel endpoint are both on a network this box is attached to.
    ///
    /// # Errors
    /// What stands in the way.
    pub fn candidate(status: &EdgeStatus) -> Result<&EdgePath, NotManageable> {
        let path = status
            .path()
            .as_ref()
            .filter(|path| path.source() == Source::Lan)
            .ok_or(NotManageable::NoLocalEdge)?;
        if status
            .edges()
            .iter()
            .any(|edge| *edge.url() == *path.url() && edge.on_network())
        {
            Ok(path)
        } else {
            Err(NotManageable::OutsideNetwork)
        }
    }

    /// Whether the edge the owner switched management on for (`managed_by`,
    /// its registrar URL) is the one this box uses now. A box that moves to
    /// another edge is not managed by it until the owner says so again.
    #[must_use]
    pub fn active(managed_by: Option<&str>, status: &EdgeStatus) -> bool {
        match (managed_by, Self::candidate(status)) {
            (Some(url), Ok(path)) => *path.url() == url,
            _ => false,
        }
    }
}
