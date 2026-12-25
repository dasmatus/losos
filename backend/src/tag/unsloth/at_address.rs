//! A client for an address the tests choose.

use super::*;

impl Unsloth {
    /// Build a client. Refuses any non-loopback base URL: nothing
    /// confidential is ever sent to a third party or hosted endpoint.
    pub(crate) fn new(base_url: &str, model: &str) -> Result<Self, String> {
        Endpoint::new(base_url, model).map(Self::with)
    }
}
