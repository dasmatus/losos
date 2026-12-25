//! The registry as it lies on disk. Reading it asks no resolver: a server
//! whose name does not resolve right now keeps its place and its owner, and
//! is only refused when it is called.

use std::path::Path;

use super::Registry;

/// The file `modules/tag.nix` names, or a test's.
pub(super) struct RegistryFile;

impl RegistryFile {
    /// What `path` holds; no file is an empty registry.
    ///
    /// # Errors
    /// When there is a file that cannot be read or is not a registry.
    /// Writing over it would lose what it holds.
    pub(super) fn read(path: &Path) -> Result<Registry, String> {
        let raw = match std::fs::read_to_string(path) {
            Ok(raw) => raw,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Registry::default()),
            Err(e) => return Err(format!("the MCP registry could not be read: {e}")),
        };
        Registry::parse(&raw)
    }
}

#[cfg(test)]
mod tests;
