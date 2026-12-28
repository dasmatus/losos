//! The refusals of the sharing gates, each a 409 whose message is the
//! sentence the owner reads.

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

/// Refused: `losos.sharingLocally` was being turned on with no local edge
/// gateway in reach. Sharing as `kindashared` goes to the gateways of the
/// box's own network and nowhere else, so an official edge does not open it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "no local edge gateway is reachable from this box, so losos.sharingLocally cannot be \
     turned on: sharing with this network goes only through a gateway on it, never \
     through an official edge. Local use keeps working."
)]
pub struct LocalGatewayRequired;
