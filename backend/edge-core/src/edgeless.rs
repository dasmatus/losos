//! A box built with `losos.edgeless`, which looks for no edge at all.

use losos_edge_path::EdgeStatus;

/// What an edgeless box is told by, and what it reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edgeless {
    /// The environment variable modules/edgeless.nix sets on lososd.
    Variable,
}

impl Edgeless {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Edgeless::Variable => "LOSOS_EDGELESS",
        }
    }

    /// Whether a value of [`Edgeless::Variable`] means edgeless: exactly `1`.
    #[must_use]
    pub fn says(value: Option<&str>) -> bool {
        value.map(str::trim) == Some("1")
    }

    /// What `GET /api/edge` reports on an edgeless box: nothing in reach,
    /// nothing searched. The route adds `edgeless: true` beside it.
    #[must_use]
    pub fn status() -> EdgeStatus {
        EdgeStatus::unknown()
    }
}
