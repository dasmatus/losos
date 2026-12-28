use super::super::{load_from, save_to, Dns, McpEntry, Transport};
use super::*;

/// A server on the network, registered by eva.
struct Server;

impl Server {
    fn at(slug: &str, url: &str) -> McpEntry {
        McpEntry::build()
            .slug(slug.into())
            .display("Notes".into())
            .transport(Transport::Http { url: url.into() })
            .enabled(true)
            .owner("eva".into())
            .granted(Vec::new())
            .done()
    }
}

#[test]
fn a_name_that_does_not_resolve_keeps_its_registration() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mcps.json");
    // `.invalid` never resolves (RFC 6761), as any name in an outage.
    let offline = Server::at("notes", "http://notes.invalid:9000/mcp");
    let kept = Registry::new(vec![offline.clone()]);
    save_to(&kept, &path).unwrap();

    let mut registry = RegistryFile::read(&path).unwrap();
    let other = Server::at("other", "http://127.0.0.1:9001/mcp");
    registry.install("eva", false, other, &Dns::lookup).unwrap();
    save_to(&registry, &path).unwrap();
    registry = RegistryFile::read(&path).unwrap();
    registry.remove("eva", false, "other").unwrap();
    save_to(&registry, &path).unwrap();
    assert_eq!(*load_from(&path).entries(), std::slice::from_ref(&offline));

    // Its slug is still its owner's, and it is refused when it is called.
    let taken = Server::at("notes", "http://127.0.0.1:9002/mcp").with_owner("bob".into());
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
