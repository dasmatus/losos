//! The version an edge names, and the moves an owner may ask for.

use super::support::{gw, lan_edge, official_edge};
use crate::{ClusterNotInReach, Health, PathNotInReach, Reach};
use losos_edge_path::EdgeStatus;

#[test]
fn health_version_is_read_from_json_and_ignored_when_the_edge_says_ok() {
    assert_eq!(
        Health::version(r#"{"version":"0.6.0"}"#).as_deref(),
        Some("0.6.0")
    );
    assert_eq!(Health::version("ok"), None);
    assert_eq!(Health::version(""), None);
    assert_eq!(Health::version(r#"{"version":""}"#), None);
}

#[test]
fn connect_needs_a_usable_gateway_from_the_last_scan() {
    let mut status = EdgeStatus::found(
        vec![lan_edge("http://office.local:8443", false)],
        true,
        None,
    );
    assert_eq!(
        Reach::connect(&status, "http://office.local:8443")
            .expect("office is in reach")
            .url()
            .as_str(),
        "http://office.local:8443"
    );
    assert!(Reach::connect(&status, "http://gone.local:8443").is_err());
    status.set_held(Some("http://office.local:8443".into()));
    assert!(Reach::connect(&status, "http://other.local:8443").is_err());
    let body = format!("{}", PathNotInReach::new("http://gone.local:8443".into()));
    assert!(!body.contains("dasmat") && !body.contains("register."));
}

#[test]
fn a_move_needs_a_gateway_of_that_cluster_in_reach() {
    let status = EdgeStatus::found(vec![gw("office", "gw-a"), official_edge()], true, None);
    assert!(Reach::join(&status, "office").is_ok());
    assert_eq!(
        Reach::join(&status, "lab")
            .unwrap_err()
            .downcast_ref::<ClusterNotInReach>(),
        Some(&ClusterNotInReach::new("lab".into()))
    );
}
