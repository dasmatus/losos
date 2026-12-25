//! The request for a Tang key of the box's own (`--tang-edge`): what the
//! edge is sent, and the claim the box keeps.

use alloc::format;
use alloc::string::{String, ToString};
use core::fmt::Display;

/// One request to the edge at this checked address
/// ([`crate::target_file::EdgeKey::address`]).
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct EdgeRequest<'text>(&'text str);

impl EdgeRequest<'_> {
    /// Curl's options. The body comes on stdin.
    #[must_use]
    pub fn curl_args() -> [&'static str; 12] {
        [
            "-sS",
            "--fail-with-body",
            "--connect-timeout",
            "10",
            "--max-time",
            "30",
            "--retry",
            "3",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
        ]
    }

    /// Where the request goes.
    #[must_use]
    pub fn url(self) -> String {
        format!("{}/tang/keys", self.0)
    }

    /// The body: only the claim secret's SHA-256, in hex.
    #[must_use]
    pub fn body(claim_hash: &str) -> String {
        format!(r#"{{"claim":"{claim_hash}"}}"#)
    }

    /// The words for a refusal, with what the edge and curl said.
    #[must_use]
    pub fn refused(self, status: impl Display, stdout: &str, stderr: &str) -> String {
        format!(
            "the edge at {} gave no Tang key ({status}): {}{}",
            self.0,
            stdout.trim(),
            stderr.trim()
        )
    }

    /// The claim file's text: the key's address and the secret that later
    /// names the box's owner to the edge.
    #[must_use]
    pub fn claim(key_url: &str, secret: &str) -> String {
        serde_json::json!({ "url": key_url, "claim": secret }).to_string()
    }

    /// The line for a key that was made.
    #[must_use]
    pub fn made(self, thumbprint: &str) -> String {
        format!(
            "losos-install: the edge {} made a Tang key for this box ({thumbprint})",
            self.0
        )
    }
}

#[cfg(test)]
mod tests;
