//! A custom domain's hold on an edge the box has since disabled.

use losos_edge_path::{Edge, EdgePath, EdgeStatus, Gateway, PathRule};
use serde_json::json;

struct Office;

impl Office {
    /// An official edge that answered, with what its passport check said.
    fn edge(name: &str, gateway: Option<Gateway>) -> Edge {
        let mut edge: Edge = serde_json::from_value(json!({
            "name": name, "url": format!("https://{name}.example"), "source": "configured",
            "official": true, "tunnel": format!("{name}.example:2333"), "tier": "tertiary",
        }))
        .expect("an edge");
        edge.set_gateway(gateway);
        edge
    }

    fn tampered() -> Gateway {
        Gateway::Disabled {
            code: "tainted".into(),
            reason: "its image is not a published one".into(),
            since: 1,
        }
    }

    fn routed(edges: Vec<Edge>, held: &EdgePath) -> EdgeStatus {
        let mut status = EdgeStatus::found(edges, true, None);
        status.route(
            &PathRule::default()
                .with_hold(Some(held))
                .with_current(Some(held.url()))
                .with_seed("box"),
        );
        status
    }
}

#[test]
fn a_held_gateway_that_was_tampered_with_is_left() {
    let held = EdgePath::of(&Office::edge("one", None));
    let trusted = Office::routed(
        vec![Office::edge("one", None), Office::edge("two", None)],
        &held,
    );
    assert_eq!(trusted.path().as_ref().map(EdgePath::url), Some(held.url()));

    let edges = vec![
        Office::edge("one", Some(Office::tampered())),
        Office::edge("two", None),
    ];
    let moved = Office::routed(edges, &held);
    let two = Some("https://two.example");
    assert_eq!(moved.path().as_ref().map(|path| path.url().as_str()), two);
    assert_eq!(moved.held().as_deref(), two, "the hold follows the box");
    assert_eq!(moved.left_banned().as_deref(), Some(held.url().as_str()));

    let alone = Office::routed(vec![Office::edge("one", Some(Office::tampered()))], &held);
    assert_eq!((alone.path(), alone.held()), (&None, &None));
}

#[test]
fn the_same_registrar_is_known_by_its_url_with_or_without_a_slash() {
    let mut held = EdgePath::of(&Office::edge("one", None));
    held.url_mut().push('/');
    let status = Office::routed(vec![Office::edge("one", Some(Office::tampered()))], &held);
    assert_eq!(*status.path(), None);
}

#[test]
fn a_held_gateway_out_of_reach_is_still_dialled() {
    let held = EdgePath::of(&Office::edge("one", None));
    let status = Office::routed(vec![Office::edge("two", None)], &held);
    assert_eq!(*status.path(), Some(held));
}
