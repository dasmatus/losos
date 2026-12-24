//! The registry as it lies on disk. Reading it asks no resolver: a server
//! whose name does not resolve right now keeps its place and its owner, and
//! is only refused when it is called.

use std::path::Path;

use serde_json::Value;

use super::{McpEntry, Registry, MAX_ENTRIES};

impl Registry {
    /// What `path` holds; no file is an empty registry.
    ///
    /// # Errors
    /// When there is a file that cannot be read or is not a registry.
    /// Writing over it would lose what it holds.
    pub fn read(path: &Path) -> Result<Self, String> {
        let raw = match std::fs::read_to_string(path) {
            Ok(raw) => raw,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("the MCP registry could not be read: {e}")),
        };
        let value: Value = serde_json::from_str(&raw)
            .map_err(|e| format!("the MCP registry is damaged and was left as it is: {e}"))?;
        let list = value
            .get("entries")
            .unwrap_or(&value)
            .as_array()
            .ok_or("the MCP registry is damaged and was left as it is: it has no entries")?;
        let entries = list
            .iter()
            .filter_map(|entry| serde_json::from_value::<McpEntry>(entry.clone()).ok())
            .filter(|entry| entry.well_formed().is_ok())
            .take(MAX_ENTRIES)
            .collect();
        Ok(Self { entries })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{load_from, save_to, Transport};
    use super::*;

    impl McpEntry {
        fn at(slug: &str, url: &str) -> Self {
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
        let offline = McpEntry::at("notes", "http://notes.invalid:9000/mcp");
        let kept = Registry {
            entries: vec![offline.clone()],
        };
        save_to(&kept, &path).unwrap();

        let mut registry = Registry::read(&path).unwrap();
        let other = McpEntry::at("other", "http://127.0.0.1:9001/mcp");
        registry.install("eva", false, other).unwrap();
        save_to(&registry, &path).unwrap();
        registry = Registry::read(&path).unwrap();
        registry.remove("eva", false, "other").unwrap();
        save_to(&registry, &path).unwrap();
        assert_eq!(load_from(&path).entries, std::slice::from_ref(&offline));

        // Its slug is still its owner's, and it is refused when it is called.
        let taken = McpEntry {
            owner: "bob".into(),
            ..McpEntry::at("notes", "http://127.0.0.1:9002/mcp")
        };
        assert!(registry.install("bob", false, taken).is_err());
        assert!(offline.checked().is_err());
        assert!(super::super::list_tools(&offline).is_err());
    }

    #[test]
    fn a_damaged_file_is_not_an_empty_registry_to_write_over() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mcps.json");
        assert_eq!(Registry::read(&path), Ok(Registry::default()));
        for damaged in ["{\"entries\":[{\"slug\"", "{\"entries\":7}", "7"] {
            std::fs::write(&path, damaged).unwrap();
            assert!(Registry::read(&path).is_err(), "{damaged}");
            assert_eq!(load_from(&path), Registry::default(), "a turn goes on");
        }
        assert!(Registry::read(dir.path()).is_err(), "unreadable");
    }
}
