//! Which edge may manage the box.

use super::support::lan_edge;
use crate::{Manager, NotManageable};
use losos_edge_path::{EdgeStatus, Source, Tier};
use std::string::{String, ToString};

/// The gateway most of these tests join.
fn office() -> String {
    "http://office.local:8443".to_string()
}

#[test]
fn only_a_local_gateway_can_manage_checked_or_not() {
    let none = EdgeStatus::found(vec![], true, None);
    assert_eq!(Manager::candidate(&none), Err(NotManageable::NoLocalEdge));

    let configured = EdgeStatus::found(
        vec![lan_edge("https://register.example", false).with_source(Source::Configured)],
        true,
        None,
    );
    assert_eq!(
        Manager::candidate(&configured),
        Err(NotManageable::NoLocalEdge)
    );

    for passport_holds in [true, false] {
        let status = EdgeStatus::found(vec![lan_edge(&office(), passport_holds)], true, None);
        let path = Manager::candidate(&status).unwrap();
        assert_eq!(*path.url(), office());
    }
}

#[test]
fn an_official_edge_never_manages_a_box_it_asks_to_manage() {
    let mut hub = lan_edge(&office(), true);
    hub.set_tier(Tier::Tertiary);
    let mut posing = lan_edge(&office(), false);
    posing.set_official_cluster(Some("eu".into()));
    for edge in [hub, posing] {
        let status = EdgeStatus::found(vec![edge], true, None);
        assert_eq!(
            Manager::candidate(&status),
            Err(NotManageable::OfficialEdge)
        );
        assert!(!Manager::active(Some(&office()), &status));
        assert_eq!(Manager::joined(&[office()], &status), None);
    }
}

#[test]
fn an_edge_outside_the_boxs_network_may_not_manage_it() {
    let mut outside = lan_edge(&office(), false);
    outside.set_on_network(false);
    let status = EdgeStatus::found(vec![outside], true, None);
    assert_eq!(
        Manager::candidate(&status),
        Err(NotManageable::OutsideNetwork)
    );
    assert!(!Manager::active(Some(&office()), &status));
    assert_eq!(Manager::joined(&[office()], &status), None);
}

#[test]
fn a_gateway_is_joined_only_when_somebody_picked_it() {
    let status = EdgeStatus::found(vec![lan_edge(&office(), false)], true, None);
    assert_eq!(Manager::joined(&[], &status), None);
    assert_eq!(
        Manager::joined(&["http://other.local:8443".into()], &status),
        None
    );
    let typed = format!("{}/", office());
    assert_eq!(Manager::joined(&[typed], &status), Some(office()));
}

#[test]
fn management_follows_the_gateway_the_box_joined() {
    let status = EdgeStatus::found(vec![lan_edge(&office(), false)], true, None);
    assert!(Manager::active(Some(&office()), &status));
    assert!(!Manager::active(None, &status));

    let other = EdgeStatus::found(vec![lan_edge("http://other.local:8443", false)], true, None);
    assert!(!Manager::active(Some(&office()), &other));

    let gone = EdgeStatus::found(vec![], true, None);
    assert!(!Manager::active(Some(&office()), &gone));
}
