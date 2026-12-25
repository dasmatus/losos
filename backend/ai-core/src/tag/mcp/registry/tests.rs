//! Who owns an entry, and what the registry's file holds of it.

use super::super::Transport;
use super::*;
use alloc::vec;
use core::net::IpAddr;

fn at(slug: &str, owner: &str) -> McpEntry {
    McpEntry::build()
        .slug(slug.into())
        .display("Notes".into())
        .transport(Transport::Http {
            url: format!("http://{slug}.lan:9000/mcp"),
        })
        .enabled(true)
        .owner(owner.into())
        .granted(Vec::new())
        .done()
}

fn lan(_: &str, _: u16) -> Result<Vec<IpAddr>, String> {
    let ip = "10.0.0.5".parse().map_err(|_| String::new())?;
    Ok(vec![ip])
}

#[test]
fn an_entry_is_its_owners_and_an_administrators() {
    let mut registry = Registry::default();
    registry
        .install("eva", false, at("notes", "eva"), &lan)
        .unwrap();
    let taken = registry.install("bob", false, at("notes", "bob"), &lan);
    assert_eq!(taken, Err("not bob's MCP: notes".into()));
    let given = registry.install("eva", false, at("notes", "bob"), &lan);
    assert_eq!(given, Err("an MCP keeps its maker".into()));
    let seen = |who, admin| registry.list(who, admin).len();
    assert_eq!(
        (seen("eva", false), seen("bob", false), seen("bob", true)),
        (1, 0, 1)
    );
    assert!(registry.remove("bob", false, "notes").is_err());
    registry.remove("eva", false, "notes").unwrap();
    assert!(registry.find("notes").is_none());
    assert_eq!(
        registry.remove("eva", false, "notes"),
        Err("no such MCP: notes".into())
    );
    // Whatever maker a person names, a new entry is their own.
    let stored = registry.install("bob", false, at("mine", "eva"), &lan);
    assert_eq!(*stored.unwrap().owner(), "bob");
}

#[test]
fn a_file_reads_back_and_a_damaged_one_is_no_empty_registry() {
    let kept = Registry {
        entries: vec![at("notes", "eva")],
    };
    let text = kept.text().unwrap();
    assert_eq!(Registry::parse(&text), Ok(kept));
    for damaged in ["{\"entries\":[{\"slug\"", "{\"entries\":7}", "7"] {
        assert!(Registry::parse(damaged).is_err(), "{damaged}");
    }
    // One bad entry costs only itself.
    let mixed = Registry::parse(r#"[{"slug":"x"},{"slug":"y"}]"#);
    assert_eq!(mixed, Ok(Registry::default()));
}

#[test]
fn a_store_entry_never_replaces_a_registered_one() {
    let mut registry = Registry {
        entries: vec![at("notes", "eva")],
    };
    registry.merge_store(vec![at("notes", "everyone"), at("time", "everyone")]);
    assert_eq!(registry.entries.len(), 2);
    assert_eq!(*registry.find("notes").unwrap().owner(), "eva");
    let many = (0..80).map(|n| at(&format!("n{n}"), "everyone")).collect();
    registry.merge_store(many);
    assert_eq!(registry.entries.len(), McpLimit::Entries.count());
}
