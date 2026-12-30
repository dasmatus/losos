//! The ports an install's page gets, and the ones it is refused.

use losos_store_core::{Ports, State, StoreInstalled};
use serde_json::{json, Value};

/// A service on the box with these settings.
fn service(values: &Value) -> StoreInstalled {
    let kept = json!({
        "installed": [{
            "id": "ins-1", "itemId": "service:x", "kind": "service", "name": "X",
            "source": "Docker Hub", "publisher": "x", "installRef": "x:1",
            "target": "box", "values": values, "installedAt": "2026-01-01T00:00:00Z",
        }],
        "shares": [],
    });
    let state: State = serde_json::from_value(kept).unwrap();
    state.installed()[0].clone()
}

fn ports(services: &[StoreInstalled]) -> Ports {
    Ports::new((30_000, 30_003), services, [30_000])
}

#[test]
fn a_service_with_a_page_gets_both_its_ports() {
    let mut free = ports(&[]);
    let grafana = free.give("grafana/grafana:latest", None).unwrap();
    assert_eq!(grafana, Some(json!({"port": 13_000, "frontPort": 30_001})));
    let second = free.give("grafana/grafana:latest", None).unwrap();
    assert_eq!(second, Some(json!({"port": 13_001, "frontPort": 30_002})));
}

#[test]
fn settings_stay_beside_the_ports() {
    let asked = json!({"release": "music", "ND_LOGLEVEL": "info", "port": 4600});
    let given = ports(&[]).give("deluan/navidrome:latest", Some(&asked));
    assert_eq!(
        given.unwrap(),
        Some(json!({
            "release": "music", "ND_LOGLEVEL": "info", "port": 4600, "frontPort": 30_001
        }))
    );
}

#[test]
fn a_port_the_image_cannot_change_is_refused_when_it_is_taken() {
    let there = [service(&json!({"port": 8096, "frontPort": 30_001}))];
    let mut free = ports(&there);
    assert!(free.give("jellyfin/jellyfin:latest", None).is_err());
    let named = json!({"frontPort": 30_001});
    assert!(free.give("grafana/grafana:latest", Some(&named)).is_err());
}

#[test]
fn a_database_and_an_unknown_image_get_no_page() {
    let mut free = ports(&[]);
    for image in ["postgres:17", "redis:8", "someone/thing@sha256:00"] {
        assert_eq!(free.give(image, None).unwrap(), None, "{image}");
    }
    let asked = json!({"port": 8000});
    let given = free.give("someone/thing:1", Some(&asked)).unwrap();
    assert_eq!(given, Some(json!({"port": 8000, "frontPort": 30_001})));
}

#[test]
fn a_box_with_no_port_left_says_so() {
    let mut free = Ports::new((30_000, 30_000), &[], [30_000]);
    let refused = free.give("grafana/grafana:latest", None).unwrap_err();
    assert!(refused.to_string().contains("no room"), "{refused}");
}
