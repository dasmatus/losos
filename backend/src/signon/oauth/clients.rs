//! The OAuth clients LosOS Login knows ([`losos_sign_in_core::oauth::clients`]),
//! read from their file, with each secret's digest from a file of its own.

pub use losos_sign_in_core::oauth::clients::{Client, Clients, GrantType};

use anyhow::Context;
use std::path::Path;

/// The files the clients are read from.
pub struct ClientsFile;

impl ClientsFile {
    /// Read and check the file at `path`.
    ///
    /// # Errors
    /// When the file cannot be read or parsed, or breaks a rule.
    pub fn load(path: &Path) -> anyhow::Result<Clients> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("reading the clients file {}", path.display()))?;
        Self::parse(&text)
    }

    /// Check the clients in `text`, reading each secret's digest file.
    ///
    /// # Errors
    /// When the text is not the file's shape or breaks a rule.
    pub fn parse(text: &str) -> anyhow::Result<Clients> {
        Clients::parse(text, &|path| {
            std::fs::read_to_string(path).with_context(|| format!("reading {path}"))
        })
    }
}
