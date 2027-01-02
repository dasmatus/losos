//! Every route `server::manage` serves is a field of the schema or kept
//! with a reason, and neither names a route that is not served.

use std::collections::BTreeSet;

use losos_edge_graph::ManageGraph;
use serde_json::Value;

/// `METHOD /path` of each `.route("/path", get(..).put(..))` in `source`.
fn served(source: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for call in source.split(".route(").skip(1) {
        let mut open = 1;
        let end = call.find(|mark: char| {
            open += i32::from(mark == '(') - i32::from(mark == ')');
            open == 0
        });
        let call = &call[..end.unwrap()];
        let Some((path, handlers)) = call
            .trim_start()
            .strip_prefix('"')
            .and_then(|call| call.split_once('"'))
        else {
            // The endpoint itself is the one route spelled another way.
            assert!(
                call.trim_start().starts_with("ManageGraph::path()"),
                "{call}"
            );
            continue;
        };
        let before = found.len();
        for method in ["get", "post", "put", "delete"] {
            let named = handlers
                .match_indices(&format!("{method}("))
                .any(|(at, _)| handlers[..at].ends_with([' ', '.']));
            if named {
                found.insert(format!("{} {path}", method.to_uppercase()));
            }
        }
        assert!(found.len() > before, "{path} has no method");
    }
    found
}

#[test]
fn every_manage_route_is_a_field_or_kept() {
    let mut served: BTreeSet<String> = [
        include_str!("../../src/server/manage.rs"),
        include_str!("../../src/server/manage/admins.rs"),
        include_str!("../../src/server/manage/fleet.rs"),
        include_str!("../../src/server/manage/gateway.rs"),
        include_str!("../../src/server/manage/graph.rs"),
        include_str!("../../src/server/manage/installs/page.rs"),
        include_str!("../../src/server/manage/people/routes.rs"),
        include_str!("../../src/server/manage/people/rules.rs"),
        include_str!("../../src/server/manage/setup.rs"),
        include_str!("../../src/server/manage/sign_in.rs"),
        include_str!("../../src/server/manage/through_box.rs"),
    ]
    .into_iter()
    .flat_map(served)
    .collect();

    for (field, route) in ManageGraph::schema().unwrap().routes() {
        let route = format!("{} {}", route.method(), route.pattern());
        assert!(served.remove(&route), "{field}: {route} is not served");
    }
    let kept: Value = serde_json::from_str(ManageGraph::kept()).unwrap();
    for (route, reason) in kept["kept"].as_object().unwrap() {
        assert!(reason.as_str().is_some_and(|reason| !reason.is_empty()));
        let before = served.len();
        match route.strip_prefix("* ") {
            Some(path) => served.retain(|route| route.split_once(' ').unwrap().1 != path),
            None => served.retain(|served| served != route),
        }
        assert!(served.len() < before, "{route} is kept and not served");
    }
    assert!(served.is_empty(), "neither a field nor kept: {served:?}");
}
