use super::*;
use serde_json::json;

#[test]
fn heartbeats_from_any_field_the_edge_sends() {
    assert_eq!(
        EdgePane::heartbeat_ago(&json!({"seenAgoSecs": 12}), 1000.0),
        Some(12.0)
    );
    assert_eq!(
        EdgePane::heartbeat_ago(&json!({"lastHeartbeat": 900}), 1000.0),
        Some(100.0)
    );
    assert_eq!(
        EdgePane::heartbeat_ago(&json!({"lastSeen": "1970-01-01T00:16:00Z"}), 1000.0),
        Some(40.0)
    );
    assert_eq!(EdgePane::heartbeat_ago(&json!({}), 1000.0), None);
}

#[test]
fn a_map_of_tenants_reads_as_a_list() {
    let tenants = EdgePane::list(&json!({"a": {"hostname": "x"}, "b": {}}));
    assert_eq!(tenants.len(), 2);
    assert_eq!(tenants[0]["id"], "a");
    assert_eq!(tenants[0]["hostname"], "x");
}
