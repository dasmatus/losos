//! The lines every request to LosOS Cloud shares.

use alloc::{format, string::String};
use core::fmt::Write as _;

/// The client lososd names itself as to LosOS Cloud.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Client {
    AdminPage,
}

impl Client {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Client::AdminPage => "LosOS admin page",
        }
    }
}

/// One request being written. HTTP/1.1 with `Connection: close`, so the
/// answer ends where the socket does.
pub(super) struct Head(String);

impl Head {
    /// The request line, the host and the person in the sign-in header
    /// (`modules/app-sign-in.nix`).
    pub(super) fn open(line: &str, user: &str) -> Head {
        Head(format!("{line} HTTP/1.1\r\nHost: localhost\r\n"))
            .with("X-Losos-Cloud-User", &Self::clean(user))
    }

    /// A value with anything that could end its line removed.
    pub(super) fn clean(value: &str) -> String {
        value
            .chars()
            .filter(|letter| !letter.is_control())
            .collect()
    }

    pub(super) fn with(mut self, name: &str, value: &str) -> Head {
        let _ = write!(self.0, "{name}: {value}\r\n");
        self
    }

    /// End the request, which has no body.
    pub(super) fn close(self, client: &str) -> String {
        let mut out = self.with("User-Agent", client).0;
        out.push_str("Connection: close\r\n\r\n");
        out
    }

    /// End the request with `body` after it.
    pub(super) fn send(mut self, kind: &str, body: &str) -> String {
        let _ = write!(
            self.0,
            "Content-Type: {kind}; charset=utf-8\r\nContent-Length: {}\r\n",
            body.len()
        );
        let mut out = self.close(Client::AdminPage.name());
        out.push_str(body);
        out
    }
}
