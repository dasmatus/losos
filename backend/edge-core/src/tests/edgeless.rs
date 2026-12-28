//! What an edgeless box says, and how the look for an edge is told.

use super::support::lan_edge;
use crate::{Discovery, Edgeless};
use losos_edge_path::EdgeStatus;
use std::string::ToString;
use std::vec::Vec;

#[test]
fn edgeless_is_exactly_one() {
    assert!(Edgeless::says(Some("1")));
    assert!(Edgeless::says(Some(" 1\n")));
    for v in [None, Some(""), Some("0"), Some("true"), Some("yes")] {
        assert!(!Edgeless::says(v), "{v:?}");
    }
}

#[test]
fn the_edgeless_status_has_nothing_in_reach() {
    let s = Edgeless::status();
    assert!(!s.reachable() && !s.official() && s.edges().is_empty() && !s.lan_searched());
    assert!(s.path().is_none() && s.configured_url().is_none());
}

#[test]
fn discovery_is_searching_until_a_browse_finishes() {
    let unknown = EdgeStatus::unknown();
    assert_eq!(Discovery::of(&unknown, false, false).as_str(), "searching");
    assert_eq!(Discovery::of(&unknown, true, false).as_str(), "searching");
    let mut empty = EdgeStatus::found(Vec::new(), true, None);
    empty.set_checked_at(Some(42));
    assert_eq!(Discovery::of(&empty, false, false).as_str(), "none");
    assert_eq!(Discovery::of(&empty, true, false).as_str(), "searching");
    let found = EdgeStatus::found(vec![lan_edge("http://edge.local:8443", false)], true, None);
    assert_eq!(Discovery::of(&found, true, false).as_str(), "found");
    assert_eq!(Discovery::of(&found, false, true).as_str(), "none");
    let doc = Discovery::json(&empty, false, false);
    assert_eq!(doc["state"], "none");
    assert_eq!(doc["lastLookedAt"], 42);
    let body = doc.to_string();
    assert!(
        !body.contains("dasmat") && !body.contains("register."),
        "discovery must not name a host, got {body}"
    );
}
