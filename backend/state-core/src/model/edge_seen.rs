//! Whether an edge has answered while the box shares.

use serde::{Deserialize, Serialize};

/// Whether an edge answered since each kind of sharing was last turned on;
/// only then can an outage pause it. Two keys of `state.json`.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields,
)]
#[fields(get, set, new)]
pub struct EdgeSeen {
    /// An edge, since `losos.sharingMyStorage` was last turned on.
    #[serde(
        rename = "sharing_edge_seen",
        default,
        skip_serializing_if = "core::ops::Not::not"
    )]
    sharing: bool,
    /// A local edge gateway, since `losos.sharingLocally` was last turned on.
    #[serde(
        rename = "local_sharing_edge_seen",
        default,
        skip_serializing_if = "core::ops::Not::not"
    )]
    local: bool,
}
