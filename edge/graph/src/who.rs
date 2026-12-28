//! Which box asks. The credentials travel in the request's `extensions`,
//! so they are in the body, as on every route, and never in the query.

use serde::{Deserialize, Serialize};

/// A box's name on the edge and its token.
#[derive(Clone, Copy, Serialize)]
pub struct Who<'a> {
    appliance_id: &'a str,
    token: &'a str,
}

impl<'a> Who<'a> {
    #[must_use]
    pub fn new(appliance_id: &'a str, token: &'a str) -> Who<'a> {
        Who {
            appliance_id,
            token,
        }
    }

    #[must_use]
    pub fn appliance_id(&self) -> &'a str {
        self.appliance_id
    }

    #[must_use]
    pub fn token(&self) -> &'a str {
        self.token
    }
}

/// The same two, as the edge reads them out of a request.
#[derive(Clone, Deserialize)]
pub struct Signed {
    appliance_id: String,
    token: String,
}

/// The one part of a request's body the credentials are in.
#[derive(Deserialize)]
struct Envelope {
    extensions: Signed,
}

impl Signed {
    #[must_use]
    pub fn appliance_id(&self) -> &str {
        &self.appliance_id
    }

    #[must_use]
    pub fn token(&self) -> &str {
        &self.token
    }

    /// Longer than any name an edge gives; a longer one is not worth a look.
    fn longest_name() -> usize {
        256
    }

    /// Who signed the request in `body`; `None` when nobody did.
    #[must_use]
    pub fn of(body: &[u8]) -> Option<Signed> {
        let envelope: Envelope = serde_json::from_slice(body).ok()?;
        let signed = envelope.extensions;
        (signed.appliance_id.len() <= Signed::longest_name()).then_some(signed)
    }
}
