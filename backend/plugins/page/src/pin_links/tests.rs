use super::PinLinks;
use crate::i18n::{Locale, Messages};
use alloc::string::ToString;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// Each link's label and address.
fn links(pins: &Value, running: Value) -> Vec<Value> {
    let messages = Messages::from_pairs(Locale::En, &[("store.kind.service", "Service")]);
    PinLinks::new(&messages)
        .with_running(running)
        .with_origin("https://losos.local".to_string())
        .of(&json!({ "pins": pins }))
        .iter()
        .map(|entry| json!([entry.label(), entry.href()]))
        .collect()
}

#[test]
fn a_service_that_runs_opens_on_its_own_port() {
    let pins = json!([{"kind": "service", "install": "ins-1"}, {"kind": "app", "release": "wiki"}]);
    let row = |state: &str| {
        json!({"services": [{
            "key": "service:ins-1", "name": "Films", "state": state, "frontPort": 30004
        }]})
    };
    let store = crate::shell::href("/apps");
    assert_eq!(
        links(&pins, row("running")),
        [
            json!(["Films", "http://losos.local:30004/"]),
            json!(["wiki", store])
        ]
    );
    assert_eq!(links(&pins, row("failed"))[0], json!(["Films", store]));
    assert_eq!(links(&pins, Value::Null)[0], json!(["Service", store]));
}

#[test]
fn a_repository_and_an_issue_keep_their_addresses() {
    let pins = json!([
        {"kind": "repo", "owner": "ada", "name": "a b"},
        {"kind": "issue", "key": "LOS-1"},
        {"kind": "link", "href": "https://example.org"}
    ]);
    assert_eq!(
        links(&pins, Value::Null),
        [
            json!(["a b", "/repos/ada/a%20b"]),
            json!(["LOS-1", "/repos/issues/LOS-1"])
        ]
    );
    assert!(!PinLinks::open_a_port(&json!({ "pins": pins })));
}
