//! What a leader does to keep three managers (`keep_managers`).

use super::fake;
use crate::docker::NodeWish;
use serde_json::{json, Value};

fn wish(name: &str, availability: &'static str) -> NodeWish {
    NodeWish::build()
        .owner(name.into())
        .node(format!("id-{name}"))
        .labels(std::collections::BTreeMap::default())
        .availability(availability)
        .done()
}

/// `/nodes` with alpha leading, beta beside it and gamma a spare worker.
fn one_vacancy() -> &'static str {
    r#"[{"ID":"id-alpha","Spec":{"Role":"manager","Availability":"active"},"Status":{"State":"ready"},"ManagerStatus":{"Leader":true}},
        {"ID":"id-beta","Spec":{"Role":"manager","Availability":"active"},"Status":{"State":"ready"},"ManagerStatus":{}},
        {"ID":"id-gamma","Spec":{"Role":"worker","Availability":"active"},"Status":{"State":"ready"}}]"#
}

#[test]
fn a_promotion_keeps_the_rest_of_the_nodes_spec() {
    let gamma = r#"{"ID":"id-gamma","Version":{"Index":7},"Status":{"State":"ready"},
        "Spec":{"Role":"worker","Availability":"active","Labels":{"losos.box":"gamma"}}}"#;
    let (_dir, daemon, rx) = fake(vec![(200, one_vacancy()), (200, gamma), (200, "")]);
    daemon
        .keep_managers(Some("id-alpha"), &[wish("gamma", "active")])
        .unwrap();
    let (line, body) = rx.iter().last().unwrap();
    assert_eq!(line, "POST /nodes/id-gamma/update?version=7 HTTP/1.0");
    let spec: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        spec,
        json!({"Role": "manager", "Availability": "active", "Labels": {"losos.box": "gamma"}})
    );
}

#[test]
fn only_the_leader_promotes() {
    for own in [Some("id-beta"), None] {
        // One answer: a second request would fail the call.
        let (_dir, daemon, rx) = fake(vec![(200, one_vacancy())]);
        daemon
            .keep_managers(own, &[wish("gamma", "active")])
            .unwrap();
        assert_eq!(rx.iter().count(), 1);
    }
}

#[test]
fn a_worker_paused_since_the_list_was_read_is_left_alone() {
    let paused = r#"{"ID":"id-gamma","Version":{"Index":8},"Status":{"State":"ready"},
        "Spec":{"Role":"worker","Availability":"pause"}}"#;
    let (_dir, daemon, rx) = fake(vec![(200, one_vacancy()), (200, paused)]);
    daemon
        .keep_managers(Some("id-alpha"), &[wish("gamma", "active")])
        .unwrap();
    assert_eq!(rx.iter().count(), 2);
}
