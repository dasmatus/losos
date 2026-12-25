//! The box's own Tang key on its edge (`--tang-edge`): the edge's address,
//! and the answer to `POST /tang/keys`.

use alloc::format;
use alloc::string::{String, ToString};
use serde::Deserialize;

/// The edge's answer: this box's id and its key's thumbprint.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct EdgeKey {
    id: String,
    thumbprint: String,
}

impl EdgeKey {
    /// An edge address for `--tang-edge`: http(s), no characters that could
    /// end a Nix string or a shell word, no trailing slash.
    ///
    /// # Errors
    /// The address is not http(s) or holds a character that is refused.
    pub fn address(url: &str) -> Result<String, String> {
        let url = url.trim().trim_end_matches('/');
        let rest = url
            .strip_prefix("http://")
            .or_else(|| url.strip_prefix("https://"))
            .ok_or_else(|| {
                format!("--tang-edge {url}: the edge's address must start with http:// or https://")
            })?;
        let refused = |letter: char| {
            letter.is_whitespace() || matches!(letter, '"' | '\'' | '$' | '`' | '\\' | '#' | '?')
        };
        if rest.is_empty() || url.contains(refused) {
            return Err(format!("--tang-edge {url}: not a usable address"));
        }
        Ok(url.to_string())
    }

    /// Read the edge's answer. Its id is checked here, as it goes into
    /// install-target.nix; the thumbprint is for whoever parses the server.
    ///
    /// # Errors
    /// The answer is not the edge's id and thumbprint.
    pub fn parse(answer: &str) -> Result<Self, String> {
        let key: Self = serde_json::from_str(answer)
            .map_err(|e| format!("the edge's Tang answer is not what it should be: {e}"))?;
        let hex = |byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
        if key.id.len() != 32 || !key.id.bytes().all(hex) {
            return Err("the edge's Tang answer carries no box id".to_string());
        }
        Ok(key)
    }

    /// The key as a Tang server `URL#THUMBPRINT` on the edge at `base`.
    #[must_use]
    pub fn server(&self, base: &str) -> String {
        format!("{base}/tang/{}#{}", self.id, self.thumbprint)
    }
}

#[cfg(test)]
mod tests;
