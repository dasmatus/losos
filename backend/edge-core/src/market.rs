//! Trading goes only to an edge gateway this box checked.

use alloc::string::String;
use losos_edge_path::{EdgeStatus, Gateway};

/// Refused: trading was asked of a box with no checked edge gateway in reach.
/// Rendered as a 409 by the HTTP layer; the message is the sentence the
/// owner reads.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "no edge this box could check is in reach, so trading is off: only a \
     gateway that proves it runs a published LosOS image and pays LosOS's \
     share may process the market. Sharing storage through any edge keeps \
     working."
)]
pub struct OfficialEdgeRequired;

/// What the market asks of the last scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarketGate;

impl MarketGate {
    /// Trading needs a checked edge gateway.
    ///
    /// # Errors
    /// [`OfficialEdgeRequired`] when none is reachable.
    pub fn check(edge: &EdgeStatus) -> Result<(), OfficialEdgeRequired> {
        if edge.official() {
            Ok(())
        } else {
            Err(OfficialEdgeRequired)
        }
    }

    /// The TLS key to pin for market requests to `url`: the one the gateway
    /// at that URL signed when it passed its checks. `None` when the edge the
    /// market talks to is not a trusted gateway, even if another edge in
    /// reach is: trading goes only to the edge that proved itself.
    #[must_use]
    pub fn pin(status: &EdgeStatus, url: &str) -> Option<String> {
        let url = url.trim_end_matches('/');
        status.edges().iter().find_map(|edge| match edge.gateway() {
            Some(Gateway::Trusted { tls_key, .. })
                if edge.url().trim_end_matches('/') == url && !tls_key.is_empty() =>
            {
                Some(tls_key.clone())
            }
            _ => None,
        })
    }
}
