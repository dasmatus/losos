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
mod tests {
    use super::super::{load_from, save_to, Dns, McpEntry, Transport};
    use super::*;

    /// A server on the network, registered by eva.
    struct Server;

    impl Server {
        fn at(slug: &str, url: &str) -> McpEntry {
            McpEntry {
                slug: slug.into(),
                display: "Notes".into(),
                transport: Transport::Http { url: url.into() },
                enabled: true,
                owner: "eva".into(),
                granted: Vec::new(),
            }
        }
    }

    #[test]
    fn a_name_that_does_not_resolve_keeps_its_registration() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mcps.json");
        // `.invalid` never resolves (RFC 6761), as any name in an outage.
        let offline = Server::at("notes", "http://notes.invalid:9000/mcp");
        let kept = Registry {
            entries: vec![offline.clone()],
        };
        save_to(&kept, &path).unwrap();

        let mut registry = RegistryFile::read(&path).unwrap();
        let other = Server::at("other", "http://127.0.0.1:9001/mcp");
        registry.install("eva", false, other, &Dns::lookup).unwrap();
        save_to(&registry, &path).unwrap();
        registry = RegistryFile::read(&path).unwrap();
        registry.remove("eva", false, "other").unwrap();
        save_to(&registry, &path).unwrap();
        assert_eq!(load_from(&path).entries, std::slice::from_ref(&offline));

        // Its slug is still its owner's, and it is refused when it is called.
        let taken = McpEntry {
            owner: "bob".into(),
            ..Server::at("notes", "http://127.0.0.1:9002/mcp")
        };
        assert!(registry.install("bob", false, taken, &Dns::lookup).is_err());
        assert!(offline.checked(&Dns::lookup).is_err());
        assert!(super::super::list_tools(&offline).is_err());
    }

    #[test]
    fn a_damaged_file_is_not_an_empty_registry_to_write_over() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mcps.json");
        assert_eq!(RegistryFile::read(&path), Ok(Registry::default()));
        for damaged in ["{\"entries\":[{\"slug\"", "{\"entries\":7}", "7"] {
            std::fs::write(&path, damaged).unwrap();
            assert!(RegistryFile::read(&path).is_err(), "{damaged}");
            assert_eq!(load_from(&path), Registry::default(), "a turn goes on");
        }
        assert!(RegistryFile::read(dir.path()).is_err(), "unreadable");
    }
}
