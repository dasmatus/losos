//! Which instances a browse leaves to resolve.

use super::support::resolved;
use crate::{Instance, Lan, Present, Resolved};
use losos_edge_path::{candidates, Advert, Source};
use serde_json::{json, Value};
use std::vec::Vec;

#[test]
fn other_service_types_unnamed_and_malformed_entries_are_skipped() {
    let mut present = Present::new();
    present.apply(&json!({"browserServiceData": [
        {"updateFlag": "added", "family": 2, "name": "printer",
         "type": "_ipp._tcp", "domain": "local", "ifindex": 2},
        // resolved leaves the name out of a plain SRV service.
        {"updateFlag": "added", "family": 2,
         "type": "_losos-edge._tcp", "domain": "local", "ifindex": 2},
        {"updateFlag": "added", "family": 2, "name": "edge",
         "type": "_losos-edge._tcp", "domain": "local", "ifindex": -1},
        {"updateFlag": "changed", "family": 2, "name": "edge",
         "type": "_losos-edge._tcp", "domain": "local", "ifindex": 2},
        {"updateFlag": "added", "family": "2", "name": "edge",
         "type": "_losos-edge._tcp", "domain": "local", "ifindex": 2},
        "added"
    ]}));
    assert_eq!(present, Present::new());
    // A reply of another shape altogether changes nothing either.
    present.apply(&json!({"browserServiceData": {}}));
    present.apply(&Value::Null);
    assert_eq!(present.to_resolve(), [] as [Instance; 0]);
}

#[test]
fn an_instance_stays_until_its_last_family_is_removed() {
    let entry = |flag: &str, family: i64, ifindex: u32| {
        json!({"updateFlag": flag, "family": family, "name": "edge",
               "type": Lan::ServiceType.as_str(), "domain": "local", "ifindex": ifindex})
    };
    let mut present = Present::new();
    present.apply(&json!({"browserServiceData": [
        entry("added", 2, 2), entry("added", 10, 2), entry("added", 2, 3),
        // resolved repeats itself after a cache revisit; still one.
        entry("added", 2, 2)
    ]}));
    let links: Vec<u32> = present.to_resolve().iter().map(Instance::ifindex).collect();
    assert_eq!(links, [2, 3]);
    present
        .apply(&json!({"browserServiceData": [entry("removed", 10, 2), entry("removed", 2, 3)]}));
    let links: Vec<u32> = present.to_resolve().iter().map(Instance::ifindex).collect();
    assert_eq!(links, [2]);
    present.apply(&json!({"browserServiceData": [entry("removed", 2, 2)]}));
    assert_eq!(present.to_resolve(), [] as [Instance; 0]);
    // Removing what was never added is not an error.
    present.apply(&json!({"browserServiceData": [entry("removed", 2, 9)]}));
    assert_eq!(present, Present::new());
}

#[test]
fn one_edge_seen_on_two_interfaces_is_one_candidate() {
    let url = ["url=http://edge.local:8443"];
    let adverts: Vec<Advert> = [
        ("edge", resolved("edge.local", 8443, &["10.0.0.2"], &url)),
        ("edge", resolved("edge.local", 8443, &["10.0.1.2"], &url)),
        ("other", resolved("other.local", 8443, &["10.0.0.3"], &[])),
    ]
    .iter()
    .filter_map(|(name, reply)| Resolved::advert(name, reply))
    .collect();
    let c = candidates(&adverts);
    assert_eq!(c.len(), 2, "{c:?}");
    assert_eq!(*c[0].url(), "http://edge.local:8443");
    assert_eq!(*c[1].url(), "http://10.0.0.3:8443");
    assert!(c.iter().all(|e| e.source() == Source::Lan));
}
