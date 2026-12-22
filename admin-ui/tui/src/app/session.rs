//! The terminal client's sign-in, handed to the app's window.

use super::Client;
use crate::envelope::unreachable;
use crate::http::{Http, Trust};
use crate::problem::Result;

impl Client {
    /// The session the box at `url`, held to `pin`, opens for the access
    /// `token`; `None` from a box that opens none.
    ///
    /// # Errors
    /// When the box cannot be reached or its certificate changed.
    pub fn session(url: &str, pin: Option<&str>, token: &str) -> Result<Option<String>> {
        let trust = pin.map_or(Trust::Public, |pin| Trust::Pinned(pin.to_string()));
        Http::new(trust)
            .session(url, token)
            .map_err(|error| unreachable(url, error))
    }

    /// Approve the code this app's own `losos` asked with, as the person
    /// whose `session` its window holds; `false` while the box wants more.
    ///
    /// # Errors
    /// When the box cannot be reached or its certificate changed.
    pub fn approve(url: &str, pin: Option<&str>, session: &str, code: &str) -> Result<bool> {
        let trust = pin.map_or(Trust::Public, |pin| Trust::Pinned(pin.to_string()));
        Http::new(trust)
            .approve(url, session, code)
            .map_err(|error| unreachable(url, error))
    }
}
