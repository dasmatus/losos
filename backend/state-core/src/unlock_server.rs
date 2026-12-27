//! The Tang server a box asks at every start before its disk opens
//! (`losos.tpm.unlockServer`): one line of `overrides.nix` that only the
//! Security pane writes, since the disk key has to be sealed to it first.

use crate::options::{Literal, Rejected};
use crate::overrides::{Overrides, Patch};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The option, without `losos.`.
const KEY: &str = "tpm.unlockServer";

/// A Tang server and the key it has to prove it holds.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct UnlockServer {
    /// `http://` or `https://`, with nothing that could end a Nix string.
    url: String,
    /// What `tang-show-keys` prints on the server.
    thumbprint: String,
}

impl UnlockServer {
    /// The server as the owner typed it.
    ///
    /// # Errors
    /// When the address or the thumbprint is not one, in a sentence.
    pub fn new(url: &str, thumbprint: &str) -> Result<Self, Rejected> {
        let url = url.trim().trim_end_matches('/');
        let thumbprint = thumbprint.trim();
        let host = url
            .strip_prefix("http://")
            .or_else(|| url.strip_prefix("https://"));
        let fits =
            |c: char| c.is_ascii_graphic() && !matches!(c, '"' | '\'' | '$' | '`' | '\\' | '#');
        if !host.is_some_and(|host| !host.is_empty() && url.chars().all(fits)) {
            return Err(Rejected::new(
                "the server's address must look like http://192.168.1.1:7500".to_string(),
            ));
        }
        let word = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
        if thumbprint.len() < 20 || !thumbprint.bytes().all(word) {
            return Err(Rejected::new(
                "the thumbprint is the line tang-show-keys prints on the server".to_string(),
            ));
        }
        Ok(Self {
            url: url.to_string(),
            thumbprint: thumbprint.to_string(),
        })
    }

    /// The server an `overrides.nix` body names.
    #[must_use]
    pub fn of(overrides: &str) -> Option<Self> {
        let raw = Overrides::new(overrides).lookup(KEY)?;
        let text = Literal::new(&raw).string()?;
        let (url, thumbprint) = text.rsplit_once('#')?;
        Self::new(url, thumbprint).ok()
    }

    /// `overrides` naming `server`, or none.
    #[must_use]
    pub fn written(overrides: &str, server: Option<&Self>) -> String {
        let lines: Vec<String> = overrides.lines().map(ToString::to_string).collect();
        let text = server.map(|s| format!("{}#{}", s.url, s.thumbprint));
        let mut body = Patch::text(KEY, text.as_deref())
            .into_lines(&lines)
            .join("\n");
        body.push('\n');
        body
    }

    /// Refuse an Apply that would change the server: the disk key would not
    /// be sealed to the new one.
    ///
    /// # Errors
    /// When `after` names another server than `before`.
    pub fn unchanged(before: &str, after: &str) -> Result<(), Rejected> {
        if Self::of(before) == Self::of(after) {
            return Ok(());
        }
        Err(Rejected::new(format!(
            "losos.{KEY} is set under Settings, Security, which seals the disk key to the server first"
        )))
    }

    /// `restored` with this box's own server: a backup may come from another
    /// box, whose disk key was sealed to its own.
    #[must_use]
    pub fn kept(before: &str, restored: &str) -> String {
        let own = Self::of(before);
        if own == Self::of(restored) {
            return restored.to_string();
        }
        Self::written(restored, own.as_ref())
    }
}

#[cfg(test)]
mod tests;
