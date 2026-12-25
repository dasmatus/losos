//! The route tests read a fixed list of sources. This one walks them all,
//! so a new file with a route cannot be left off both lists.

use std::path::{Path, PathBuf};

/// Sources that add a route no list needs, and why.
fn exempt() -> [(&'static str, &'static str); 2] {
    [
        ("server/graph.rs", "the GraphQL endpoint itself"),
        (
            "server/provider.rs",
            "Traefik's own loopback listener, which no box or browser reaches",
        ),
    ]
}

/// Every source below `src` that adds a route, by its path there. A
/// `tests.rs` serves stand-ins, never the edge.
fn routed(src: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut folders: Vec<PathBuf> = vec![src.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).expect("a folder of sources") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let rust = path.extension().is_some_and(|kind| kind == "rs");
            if !rust || path.file_name().is_some_and(|name| name == "tests.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("a source");
            if text.contains(".route(") {
                let name = path.strip_prefix(src).expect("a path below src");
                found.push(name.to_string_lossy().into_owned());
            }
        }
    }
    found
}

#[test]
fn every_source_with_a_route_is_on_a_list() {
    let lists = concat!(
        include_str!("table.rs"),
        include_str!("../manage/graph_routes.rs")
    );
    let listed = |name: &str| lists.contains(&format!("include_str!(\"../../src/{name}\")"));
    let found = routed(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
    assert!(found.len() > 10, "the sources were not read: {found:?}");
    let missing: Vec<_> = found
        .iter()
        .filter(|name| !listed(name))
        .filter(|name| !exempt().iter().any(|(known, _)| known == name))
        .collect();
    assert!(
        missing.is_empty(),
        "add these to `sources` in graph/table.rs, or to manage/graph_routes.rs: {missing:?}"
    );
    for (name, reason) in exempt() {
        let routes = found.iter().any(|seen| seen == name);
        assert!(routes, "{name} ({reason}) adds no route any more");
        assert!(!listed(name), "{name} is listed: {reason} does not hold");
    }
}
