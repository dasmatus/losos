//! `discovery` on `GET /api/edge`: how the look for an edge is going.

use losos_edge_path::EdgeStatus;
use serde_json::{json, Value};

/// How the look for an edge gateway is going. The words never name a host:
/// the edges list does that once one answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Discovery {
    /// A browse finished with none, or the box is edgeless and does not look.
    None,
    /// The box is browsing, or has not finished a browse yet.
    Searching,
    /// At least one edge answers.
    Found,
}

impl Discovery {
    #[must_use]
    pub fn of(status: &EdgeStatus, scanning: bool, edgeless: bool) -> Self {
        if edgeless {
            Discovery::None
        } else if status.reachable() {
            Discovery::Found
        } else if scanning || status.checked_at().is_none() {
            Discovery::Searching
        } else {
            Discovery::None
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Discovery::None => "none",
            Discovery::Searching => "searching",
            Discovery::Found => "found",
        }
    }

    /// The state and when the last browse finished (`lastLookedAt`, the same
    /// instant as `checkedAt`).
    #[must_use]
    pub fn json(status: &EdgeStatus, scanning: bool, edgeless: bool) -> Value {
        json!({
            "state": Self::of(status, scanning, edgeless).as_str(),
            "lastLookedAt": status.checked_at(),
        })
    }
}
