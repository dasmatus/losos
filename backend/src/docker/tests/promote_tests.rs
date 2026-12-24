//! Which workers the managers promote to keep three ([`Voter`]).

use super::fake;
use crate::docker::promote::Voter;
use crate::docker::NodeWish;
use serde_json::{json, Value};

/// A node as `/nodes` lists it; `raft` is whether Raft has it.
fn node(name: &str, role: &str, state: &str, raft: bool) -> Value {
    let mut node = json!({
        "ID": format!("id-{name}"),
        "Description": {"Hostname": name},
        "Spec": {"Role": role, "Availability": "active"},
        "Status": {"State": state},
    });
    if raft {
        node["ManagerStatus"] = json!({"Reachability": "reachable"});
    }
    node
}

fn wish(name: &str, availability: &'static str) -> NodeWish {
    NodeWish {
        owner: name.into(),
        node: format!("id-{name}"),
        labels: std::collections::BTreeMap::default(),
        availability,
    }
}

fn promoted(nodes: &[Value], wishes: &[NodeWish]) -> Vec<String> {
    let nodes: Vec<Voter> = nodes.iter().map(Voter::read).collect();
    Voter::to_promote(&nodes, wishes)
        .into_iter()
        .map(|voter| voter.id)
        .collect()
}

fn two_managers() -> Vec<Value> {
    vec![
        node("alpha", "manager", "ready", true),
        node("beta", "manager", "ready", true),
    ]
}

#[test]
fn a_half_joined_manager_does_not_hold_its_boxs_worker_back() {
    let mut nodes = two_managers();
    let mut ghost = node("gamma", "manager", "down", false);
    ghost["ID"] = json!("id-ghost");
    nodes.push(ghost);
    nodes.push(node("gamma", "worker", "ready", false));
    assert_eq!(promoted(&nodes, &[wish("gamma", "active")]), ["id-gamma"]);
}

#[test]
fn three_managers_promote_nobody_even_while_one_reboots() {
    let mut nodes = two_managers();
    nodes.push(node("delta", "manager", "down", true));
    nodes.push(node("gamma", "worker", "ready", false));
    let nobody: [String; 0] = [];
    assert_eq!(promoted(&nodes, &[wish("gamma", "active")]), nobody);
}

#[test]
fn a_promotion_under_way_counts() {
    let mut nodes = two_managers();
    nodes.push(node("delta", "manager", "ready", false));
    nodes.push(node("gamma", "worker", "ready", false));
    let nobody: [String; 0] = [];
    assert_eq!(promoted(&nodes, &[wish("gamma", "active")]), nobody);
}

#[test]
fn only_ready_active_workers_with_an_offer_go_lowest_name_first() {
    let mut paused = node("bravo", "worker", "ready", false);
    paused["Spec"]["Availability"] = json!("pause");
    let nodes = [
        node("alpha", "manager", "ready", true),
        node("zeta", "worker", "ready", false),
        paused,
        node("charlie", "worker", "down", false),
        node("delta", "worker", "ready", false),
        node("echo", "worker", "ready", false),
        node("foxtrot", "worker", "ready", false),
        node("golf", "worker", "ready", false),
    ];
    let wishes = [
        wish("zeta", "active"),
        wish("golf", "active"),
        wish("foxtrot", "active"),
        wish("echo", "drain"),
        wish("charlie", "active"),
        wish("bravo", "active"),
    ];
    assert_eq!(promoted(&nodes, &wishes), ["id-foxtrot", "id-golf"]);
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
