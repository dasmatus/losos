//! The server's settings: plans, and what they ask of the server.

use crate::setup::{Calls, Entry, Found, Plan};
use serde_json::{json, Value};
use std::string::ToString;

fn plan(v: &Value) -> Plan {
    Plan::parse(&v.to_string()).unwrap()
}

fn listeners() -> Entry {
    plan(&json!({ "entries": [{
        "type": "x:NetworkListener", "key": "name", "only": true,
        "items": [{ "name": "http", "bind": { "127.0.0.1:8096": true }, "protocol": "http" }]
    }]}))
    .entries_mut()
    .remove(0)
}

#[test]
fn an_entry_has_exactly_one_shape() {
    for bad in [
        json!({ "entries": [{ "type": "x:Cache" }] }),
        json!({ "entries": [{ "type": "x:Cache", "singleton": true }] }),
        json!({ "entries": [{ "type": "x:Domain", "items": [{ "name": "a" }] }] }),
        json!({ "entries": [{ "type": "x:Domain", "key": "name", "items": [{}] }] }),
        json!({ "entries": [{ "type": "x:Cache", "singleton": true, "value": {}, "all": {} }] }),
        json!({ "entries": [{ "type": "x:Cache", "singletons": true }] }),
    ] {
        assert!(Plan::parse(&bad.to_string()).is_err(), "{bad}");
    }
}

#[test]
fn the_first_start_makes_the_listener_and_nothing_else() {
    let args = listeners()
        .set_args(&[], &Found::default())
        .unwrap()
        .unwrap();
    assert_eq!(
        args,
        json!({ "create": { "i0": { "name": "http", "bind": { "127.0.0.1:8096": true }, "protocol": "http" } } })
    );
}

#[test]
fn defaults_made_by_an_older_start_are_destroyed() {
    let existing = [
        json!({ "id": "a", "name": "smtp", "bind": { "[::]:25": true }, "protocol": "smtp" }),
        json!({ "id": "b", "name": "http", "bind": { "[::]:8080": true }, "protocol": "http" }),
    ];
    let args = listeners()
        .set_args(&existing, &Found::default())
        .unwrap()
        .unwrap();
    assert_eq!(
        args,
        json!({
            "update": { "b": { "bind": { "127.0.0.1:8096": true } } },
            "destroy": ["a"]
        })
    );
}

#[test]
fn a_second_run_changes_nothing() {
    let existing = [
        json!({ "id": "b", "name": "http", "bind": { "127.0.0.1:8096": true }, "protocol": "http", "useTls": true }),
    ];
    assert_eq!(
        listeners().set_args(&existing, &Found::default()).unwrap(),
        None
    );
}

#[test]
fn a_singleton_is_patched_where_it_differs() {
    let e = plan(&json!({ "entries": [{ "type": "x:Cache", "singleton": true,
            "value": { "messagesLarge": 0, "messages": 33_554_432 } }] }))
    .entries_mut()
    .remove(0);
    let cur = [json!({ "id": "singleton", "messagesLarge": 536_870_912, "messages": 33_554_432 })];
    assert_eq!(
        e.set_args(&cur, &Found::default()).unwrap().unwrap(),
        json!({ "update": { "singleton": { "messagesLarge": 0 } } })
    );
    assert_eq!(
        e.get_call(),
        json!(["x:Cache/get", { "ids": ["singleton"] }, "g"])
    );
}

#[test]
fn all_reaches_every_object() {
    let e = plan(&json!({ "entries": [{ "type": "x:Application", "all": { "enable": false } }] }))
        .entries_mut()
        .remove(0);
    let cur = [
        json!({ "id": "w", "enable": true }),
        json!({ "id": "x", "enable": false }),
    ];
    assert_eq!(
        e.set_args(&cur, &Found::default()).unwrap().unwrap(),
        json!({ "update": { "w": { "enable": false } } })
    );
}

#[test]
fn a_reference_is_the_id_an_earlier_entry_found_or_made() {
    let p = plan(&json!({ "entries": [
        { "type": "x:Domain", "key": "name", "items": [{ "name": "box.home.arpa" }] },
        { "type": "x:SystemSettings", "singleton": true,
          "value": { "defaultDomainId": { "$ref": ["x:Domain", "name", "box.home.arpa"] } } }
    ]}));
    let mut found = Found::default();
    assert!(p.entries()[1].set_args(&[], &found).is_err());
    let made = json!({ "created": { "i0": { "id": "d1" } } });
    found.remember(&p.entries()[0], &[], Some(&made));
    assert_eq!(
        p.entries()[1]
            .set_args(&[json!({ "id": "singleton" })], &found)
            .unwrap()
            .unwrap(),
        json!({ "update": { "singleton": { "defaultDomainId": "d1" } } })
    );
    let mut found = Found::default();
    found.remember(
        &p.entries()[0],
        &[json!({ "id": "d0", "name": "box.home.arpa" })],
        None,
    );
    assert_eq!(found.id("x:Domain", "name", "box.home.arpa"), Some("d0"));
}

#[test]
fn a_refusal_is_named() {
    assert_eq!(Calls::refused(&json!({ "created": {} })), None);
    assert_eq!(
        Calls::refused(&json!({ "notCreated": { "i0": { "type": "invalidProperties" } } }))
            .unwrap(),
        r#"notCreated i0: {"type":"invalidProperties"}"#
    );
    assert!(Calls::answer(
        &json!({ "methodResponses": [["error", { "type": "forbidden" }, "g"]] }),
        "x:Cache/get"
    )
    .is_err());
}
