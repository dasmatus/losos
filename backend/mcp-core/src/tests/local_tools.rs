use serde_json::{json, Value};

use super::fakes::{call, call_with, FakeBox, FakeRegistry};
use crate::caller::Caller;

fn owner() -> FakeBox {
    FakeBox::answering(&[
        ("whoami", json!({ "name": "ema", "admin": false })),
        ("tagView", json!({ "skills": [{ "slug": "cook" }] })),
    ])
}

fn server() -> Value {
    json!({ "slug": "notes", "display": "Notes", "transport": { "type": "stdio" } })
}

fn validation(text: &str) -> Value {
    let mut envelope: Value = serde_json::from_str(text).unwrap();
    envelope["validation"].take()
}

#[test]
fn an_install_is_read_back_and_a_removal_looked_for() {
    let registry = FakeRegistry::default();
    let (text, _) = call_with(&owner(), &registry, "mcp_install", &server());
    let proof = validation(&text);
    assert_eq!(proof["route"], "/var/lib/losos/tag/mcps.json");
    assert_eq!(proof["status"], "written");
    assert_eq!(
        proof["document"],
        json!({ "slug": "notes", "owner": "ema" })
    );
    assert!(registry.servers().borrow()["notes"].is_enabled());

    let slug = json!({ "slug": "notes", "confirm": "mcp_remove" });
    let (text, _) = call_with(&owner(), &registry, "mcp_remove", &slug);
    let proof = validation(&text);
    assert_eq!(
        proof["document"],
        json!({ "slug": "notes", "removed": true })
    );
    let (text, failed) = call_with(&owner(), &registry, "mcp_remove", &slug);
    assert_eq!(validation(&text)["error"], "not ema's MCP: notes");
    assert!(failed);
}

#[test]
fn an_install_the_file_lost_does_not_match() {
    let registry = FakeRegistry::default().with_forgetful(true);
    let (text, _) = call_with(&owner(), &registry, "mcp_install", &server());
    let proof = validation(&text);
    assert_eq!(
        (&proof["document"], &proof["matched"]),
        (&Value::Null, &json!(false))
    );
}

#[test]
fn an_install_says_what_is_missing() {
    for (field, wanted) in [
        ("slug", "an MCP needs slug"),
        ("display", "an MCP needs display"),
        ("transport", "an MCP needs a transport"),
    ] {
        let mut args = server();
        args.as_object_mut().unwrap().remove(field);
        let (text, _) = call(&owner(), "mcp_install", &args);
        assert_eq!(validation(&text)["error"], wanted);
    }
}

#[test]
fn a_bad_transport_is_told_before_a_missing_name() {
    let (text, _) = call(&owner(), "mcp_install", &json!({ "transport": 1 }));
    let error = validation(&text)["error"].take();
    assert_eq!(error, "an MCP transport: no object");
}

#[test]
fn an_install_keeps_what_the_agent_chose() {
    let registry = FakeRegistry::default();
    let mut args = server();
    args["owner"] = json!("everyone");
    args["enabled"] = json!(false);
    call_with(&owner(), &registry, "mcp_install", &args);
    let servers = registry.servers().borrow();
    assert_eq!(servers["notes"].owner(), "everyone");
    assert!(!servers["notes"].is_enabled());
}

#[test]
fn the_looks_answer_their_own_document() {
    for (name, wanted) in [
        ("mcp_list", json!({ "entries": [{ "seen-by": "ema" }] })),
        (
            "store_installed_services",
            json!({ "items": [], "total": 0 }),
        ),
        ("skill_list", json!({ "skills": [{ "slug": "cook" }] })),
    ] {
        let (text, _) = call(&owner(), name, &json!({}));
        let envelope: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(envelope["answer"], wanted, "{name}");
        assert_eq!(envelope["validation"]["document"], wanted, "{name}");
        assert_eq!(envelope["validation"]["status"], "read", "{name}");
    }
}

#[test]
fn a_caller_is_who_the_box_says() {
    let named = Caller::of(&json!({ "name": "ema", "admin": true })).unwrap();
    assert_eq!((named.name(), named.is_admin()), ("ema", true));
    let spare_key = Caller::of(&json!({ "admin": true })).unwrap();
    assert_eq!((spare_key.name(), spare_key.is_admin()), ("admin", true));
    assert_eq!(Caller::of(&json!({ "name": "" })), None);

    let nobody = FakeBox::answering(&[("whoami", json!({}))]);
    let (text, _) = call(&nobody, "mcp_list", &json!({}));
    assert_eq!(
        validation(&text)["error"],
        "the token carries no person to own an MCP"
    );
}
