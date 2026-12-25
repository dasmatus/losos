//! The relying party: the name a passkey is made for is the name the box
//! was opened by, without its port, and the page asking must be served
//! over HTTPS from that name (or over HTTP from an onion address, which
//! Tor Browser counts as secure).

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

/// The name and the origins a ceremony belongs to.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(id))]
pub struct Party {
    id: String,
    origins: Vec<String>,
}

impl Party {
    /// The name shown by the browser when it asks.
    #[must_use]
    pub fn display_name() -> &'static str {
        "LosOS Login"
    }

    /// The party for a page opened at `host` (a name, maybe with a port);
    /// nothing for an address, which passkeys cannot be made for.
    #[must_use]
    pub fn of(host: &str) -> Option<Party> {
        let host = host.trim().to_ascii_lowercase();
        let id = match host.rsplit_once(':') {
            Some((name, port)) if port.bytes().all(|b| b.is_ascii_digit()) => name.to_owned(),
            Some(_) => return None,
            None => host.clone(),
        };
        let named = id
            .split('.')
            .any(|label| !label.is_empty() && !label.bytes().all(|b| b.is_ascii_digit()));
        let shaped = id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.');
        if id.is_empty() || !named || !shaped {
            return None;
        }
        let mut origins = vec![format!("https://{host}")];
        if id.rsplit('.').next() == Some("onion") {
            origins.push(format!("http://{host}"));
        }
        Some(Party { id, origins })
    }

    /// Whether a page at `origin` may answer for this party.
    #[must_use]
    pub fn allows(&self, origin: &str) -> bool {
        self.origins.iter().any(|allowed| allowed == origin)
    }
}
