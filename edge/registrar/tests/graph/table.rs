//! The schema's routes and the ones kept as they are, held to the route
//! calls in the registrar's sources: axum lists no routes at run time.

use std::collections::BTreeSet;

use losos_edge_graph::EdgeGraph;
use serde_json::Value;

/// The sources that add a route, all but the GraphQL endpoint's own.
fn sources() -> [&'static str; 13] {
    [
        include_str!("../../src/server/router.rs"),
        include_str!("../../src/server/tang.rs"),
        include_str!("../../src/server/ci.rs"),
        include_str!("../../src/server/ci_artifacts.rs"),
        include_str!("../../src/server/t3code_env.rs"),
        include_str!("../../src/server/vm.rs"),
        include_str!("../../src/server/storage/mod.rs"),
        include_str!("../../src/server/llm.rs"),
        include_str!("../../src/server/jobs.rs"),
        include_str!("../../src/server/manage.rs"),
        include_str!("../../src/server/manage/gateway.rs"),
        include_str!("../../src/server/manage/installs/boot.rs"),
        include_str!("../../src/server/sign_in.rs"),
    ]
}

/// `METHOD /path` of every `.route(` call; `*` for a route of any method.
fn served() -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for source in sources() {
        for call in source.split(".route(").skip(1) {
            let call = arguments(call);
            let (path, handlers) = call.split_once(',').expect("a path and its handlers");
            let path = match path.trim().strip_prefix('"') {
                Some(quoted) => quoted.trim_end_matches('"').to_string(),
                None => named(path.trim()),
            };
            for method in methods(handlers) {
                found.insert(format!("{method} {path}"));
            }
        }
    }
    found
}

/// The text of a call up to its closing parenthesis.
fn arguments(text: &str) -> &str {
    let mut depth = 0;
    let end = text.find(|letter| {
        match letter {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        depth < 0
    });
    &text[..end.expect("a closing parenthesis")]
}

/// The paths spelled as a constant.
fn named(constant: &str) -> String {
    match constant {
        "OPERATOR_CALL_ROUTE" => "/operator/call".to_string(),
        "secondary::SYNC_ROUTE" => losos_registrar::secondary::SYNC_ROUTE.to_string(),
        other => panic!("{other} is a path this test does not know"),
    }
}

fn methods(handlers: &str) -> Vec<&'static str> {
    let known = [
        ("get(", "GET"),
        ("post(", "POST"),
        ("put(", "PUT"),
        ("delete(", "DELETE"),
        ("any(", "*"),
    ];
    let calls = |name: &str| {
        handlers.match_indices(name).any(|(at, _)| {
            let before = handlers[..at].chars().next_back();
            !before.is_some_and(|letter| letter.is_alphanumeric() || letter == '_')
        })
    };
    let found: Vec<_> = known
        .iter()
        .filter(|(name, _)| calls(name))
        .map(|(_, method)| *method)
        .collect();
    assert!(!found.is_empty(), "no method in {handlers}");
    found
}

/// Whether a kept entry covers `route`: the same one, or, for an entry of
/// any method, its path and everything below a `{*rest}`.
fn covers(entry: &str, route: &str) -> bool {
    let (method, pattern) = entry.split_once(' ').expect("METHOD /path");
    let (_, path) = route.split_once(' ').expect("METHOD /path");
    let below = |stem| path.starts_with(stem);
    entry == route
        || method == "*" && (pattern == path || pattern.strip_suffix("{*rest}").is_some_and(below))
}

#[test]
fn every_route_is_a_field_or_kept_with_its_reason() {
    let graph = EdgeGraph::new().expect("the schema");
    let fields: BTreeSet<String> = graph
        .schema()
        .routes()
        .iter()
        .map(|(_, route)| format!("{} {}", route.method(), route.pattern()))
        .collect();
    assert_eq!(
        fields.len(),
        graph.schema().routes().len(),
        "one field each"
    );
    let kept: Value = serde_json::from_str(EdgeGraph::kept()).expect("kept.json");
    let kept = kept["kept"].as_object().expect("the kept routes");
    let served = served();
    assert!(served.len() > 80, "the sources were not read: {served:?}");

    let gone: Vec<_> = fields.difference(&served).collect();
    assert!(gone.is_empty(), "fields of no route: {gone:?}");
    for (entry, reason) in kept {
        assert!(reason.as_str().is_some_and(|why| why.len() > 10), "{entry}");
        let on = served.iter().filter(|route| covers(entry, route));
        assert!(on.count() > 0, "{entry} is kept and is no route");
        let both = fields.iter().any(|field| covers(entry, field));
        assert!(!both, "{entry} is kept and a field");
    }
    let missing: Vec<_> = served
        .iter()
        .filter(|route| !fields.contains(*route))
        .filter(|route| !kept.keys().any(|entry| covers(entry, route)))
        .collect();
    assert!(missing.is_empty(), "neither a field nor kept: {missing:?}");
}
