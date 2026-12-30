//! The tiers of a link.

use serde::{Deserialize, Serialize};

/// The tier of a connection (handbook/docs/in-depth/edge-federation.md,
/// "Three tiers"). A box's own link is secondary or tertiary; primary links
/// join edges to edges, and a box only ever sees them reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    /// Edge to edge: the main cluster.
    Primary,
    /// Box to a local edge gateway: a secondary cluster.
    Secondary,
    /// Box straight to an official edge.
    Tertiary,
}

impl Tier {
    /// What an edge an older build wrote down counts as.
    pub(crate) fn secondary() -> Self {
        Tier::Secondary
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Tier::Primary => "primary",
            Tier::Secondary => "secondary",
            Tier::Tertiary => "tertiary",
        }
    }
}
