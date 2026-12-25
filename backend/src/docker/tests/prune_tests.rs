use super::fake;
use crate::docker::Engine;

/// `/nodes` as a manager answers it: beta tried to join as a manager, was
/// turned away before Raft took it in, and came back under a new id.
fn half_joined() -> &'static str {
    r#"[{"ID":"old","Description":{"Hostname":"beta"},"Spec":{"Role":"manager"},"Status":{"State":"down"}},
        {"ID":"new","Description":{"Hostname":"beta"},"Spec":{"Role":"manager"},"Status":{"State":"ready"},"ManagerStatus":{"Reachability":"reachable"}}]"#
}

#[test]
fn a_box_raft_never_took_in_is_no_manager() {
    let (_dir, daemon, _rx) = fake(vec![(200, half_joined())]);
    let nodes = daemon.swarm_nodes().unwrap();
    let roles: Vec<&str> = nodes.iter().map(|node| node.role().as_str()).collect();
    assert_eq!(roles, ["worker", "manager"]);
}

#[test]
fn its_dead_entry_is_removed_without_a_demotion() {
    let (_dir, daemon, rx) = fake(vec![(200, half_joined()), (200, "")]);
    daemon.prune_ghosts().unwrap();
    assert_eq!(rx.recv().unwrap().0, "GET /nodes HTTP/1.0");
    assert_eq!(
        rx.recv().unwrap().0,
        "DELETE /nodes/old?force=true HTTP/1.0"
    );
}

/// Two entries no box ever connected under, one of them made just now, and
/// an unnamed one that Raft did take in.
fn refused(now: &str) -> String {
    let entry = |id: &str, created: &str, more: &str| {
        format!(
            r#"{{"ID":"{id}","CreatedAt":"{created}","Description":{{}},"Spec":{{"Role":"manager"}},"Status":{{"State":"unknown"}}{more}}}"#
        )
    };
    let raft = r#","ManagerStatus":{"Reachability":"reachable"}"#;
    let long_ago = "2026-12-01T10:00:00.620085915Z";
    let nodes = [
        entry("refused", long_ago, ""),
        entry("joining", now, ""),
        entry("in-raft", long_ago, raft),
    ];
    format!("[{}]", nodes.join(","))
}

#[test]
fn a_refused_join_is_cleared_once_it_is_old() {
    let answer = refused(&chrono::Utc::now().to_rfc3339());
    let (_dir, daemon, rx) = fake(vec![(200, answer.leak()), (200, "")]);
    daemon.prune_ghosts().unwrap();
    assert_eq!(rx.recv().unwrap().0, "GET /nodes HTTP/1.0");
    assert_eq!(
        rx.recv().unwrap().0,
        "DELETE /nodes/refused?force=true HTTP/1.0"
    );
    assert!(rx.recv().is_err(), "nothing else is removed");
}
