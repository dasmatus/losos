//! The refusals of the sharing gates, each a 409 whose message is the
//! sentence the owner reads.

use alloc::string::String;

/// Refused: a network-dependent sharing setting was being turned on with no
/// edge in reach.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(get, new)]
#[error(
    "no edge gateway is reachable from this box, so {setting} cannot be turned on: \
     storage can only be shared through an edge. Local use keeps working."
)]
pub struct EdgeRequired {
    /// The setting that was refused, in its `losos.*` spelling.
    setting: &'static str,
}

/// Refused: a setting only an edge can serve was being turned on on a box
/// built edgeless. The HTTP layer adds `edgeless: true`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(get, new)]
#[error(
    "this box runs without an edge (losos.edgeless), so {setting} cannot be turned on: \
     it only works through an edge. Boxes on this network still share files and edit \
     together."
)]
pub struct EdgelessRefusal {
    /// The setting that was refused, in its `losos.*` spelling.
    setting: &'static str,
}

/// Refused: the box joined a local edge gateway, which sets this option the
/// same on all its boxes. The HTTP layer adds `managedByEdge: true`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(get, new)]
#[error(
    "{setting} is set on the edge gateway this box is joined to ({gateway}). Change it \
     there, or leave the gateway on the Mesh page."
)]
pub struct ManagedByEdge {
    /// The first setting that was refused, in its `losos.*` spelling.
    setting: String,
    /// The gateway's address.
    gateway: String,
}
