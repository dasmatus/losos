//! Which edge may manage the box.

use super::support::lan_edge;
use crate::{Manager, NotManageable};
use losos_edge_path::{Edge, EdgeStatus, Source};

#[test]
fn only_a_local_edge_can_manage_checked_or_not() {
    let none = EdgeStatus::found(vec![], true, None);
    assert_eq!(Manager::candidate(&none), Err(NotManageable::NoLocalEdge));

    let configured = EdgeStatus::found(
        vec![Edge {
            source: Source::Configured,
            ..lan_edge("https://register.example", false)
        }],
        true,
        None,
    );
    assert_eq!(
        Manager::candidate(&configured),
        Err(NotManageable::NoLocalEdge)
    );

    let checked = EdgeStatus::found(vec![lan_edge("http://office.local:8443", true)], true, None);
    assert_eq!(
        Manager::candidate(&checked).map(|p| p.url.as_str()),
        Ok("http://office.local:8443")
    );

    let company = EdgeStatus::found(
        vec![lan_edge("http://office.local:8443", false)],
        true,
        None,
    );
    assert_eq!(
        Manager::candidate(&company).map(|p| p.url.as_str()),
        Ok("http://office.local:8443")
    );
}

#[test]
fn an_edge_outside_the_boxs_network_may_not_manage_it() {
    let mut outside = lan_edge("http://office.local:8443", false);
    outside.on_network = false;
    let status = EdgeStatus::found(vec![outside], true, None);
    assert_eq!(
        Manager::candidate(&status),
        Err(NotManageable::OutsideNetwork)
    );
    assert!(!Manager::active(Some("http://office.local:8443"), &status));
}

#[test]
fn management_follows_the_edge_it_was_switched_on_for() {
    let office = EdgeStatus::found(
        vec![lan_edge("http://office.local:8443", false)],
        true,
        None,
    );
    assert!(Manager::active(Some("http://office.local:8443"), &office));
    assert!(!Manager::active(None, &office));

    let other = EdgeStatus::found(vec![lan_edge("http://other.local:8443", false)], true, None);
    assert!(!Manager::active(Some("http://office.local:8443"), &other));

    let gone = EdgeStatus::found(vec![], true, None);
    assert!(!Manager::active(Some("http://office.local:8443"), &gone));
}
