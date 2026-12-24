//! Which box asks. The credentials travel in the request's `extensions`,
//! so they are in the body, as on every route, and never in the query.

use serde::{Deserialize, Serialize};

/// A box's name on the edge and its token.
#[derive(Clone, Copy, Serialize)]
pub struct Who<'a> {
    pub appliance_id: &'a str,
    pub token: &'a str,
}

/// The same two, as the edge reads them out of a request.
#[derive(Clone, Deserialize)]
pub struct Signed {
    pub appliance_id: String,
    pub token: String,
}

/// The one part of a request's body the credentials are in.
#[derive(Deserialize)]
struct Envelope {
    extensions: Signed,
}

impl Signed {
    /// Who signed the request in `body`; `None` when nobody did.
    #[must_use]
    pub fn of(body: &[u8]) -> Option<Signed> {
        let envelope: Envelope = serde_json::from_slice(body).ok()?;
        Some(envelope.extensions)
    }
}
