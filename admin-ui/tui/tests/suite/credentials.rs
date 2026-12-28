//! `losos credentials`: the store as a terminal shows it, and a new value.

use crate::common::{mock, owner, Client, Handler};
use serde_json::json;

/// A box with three credentials. A name in a path arrives as a URL spells it.
fn box_handler() -> Box<Handler> {
    let route = |method: &str, path: &str| match (method, path) {
        ("GET", "/api/credentials") => (
            200,
            json!({
                "key": "tpm2",
                "credentials": [
                    { "name": "admin-token", "app": "admin", "source": "box", "set": true,
                      "updated": 1_760_000_000, "services": ["lososd"], "rotate": false,
                      "adopted": true, "remade": false },
                    { "name": "authelia-session", "app": "login", "source": "box", "set": true,
                      "updated": 1_760_000_000, "services": ["authelia-losos"], "rotate": true,
                      "adopted": false, "remade": false },
                    { "name": "backup-bucket", "app": "backup", "source": "owner", "set": false,
                      "updated": null, "services": [], "rotate": false,
                      "adopted": false, "remade": false },
                ],
            }),
        ),
        ("POST", "/api/credentials/authelia-session/rotate") => (
            200,
            json!({ "credential": { "name": "authelia-session", "services": ["authelia-losos"] } }),
        ),
        ("POST", "/api/credentials/admin-token/rotate") => (
            409,
            json!({ "error": "admin-token cannot be made new here" }),
        ),
        _ => (404, json!({ "error": "no such route" })),
    };
    Box::new(move |method, path, _body| route(method, &path.replace("%2D", "-")))
}

#[test]
fn lists_the_credentials_of_a_box_and_makes_one_new() {
    let me = owner();
    let host = mock(false, me.key().armored_public(), box_handler());
    let client = Client::new();
    let r = client.run(&["login", host.url()], "");
    assert_eq!(r.code(), 0, "{}", *r.err());

    let r = client.run(&["credentials", "list"], "");
    assert_eq!(r.code(), 0, "{}", *r.err());
    assert!(
        r.out().starts_with("Sealed to this box's TPM."),
        "{}",
        r.out()
    );
    let row = |name: &str| {
        r.out()
            .lines()
            .find(|l| l.starts_with(name))
            .unwrap_or_else(|| panic!("no row for {name}: {}", r.out()))
            .to_string()
    };
    assert!(row("admin-token").contains("made by the box"));
    assert!(row("admin-token").contains("2025-10-09"));
    assert!(row("admin-token").contains("read by lososd"));
    assert!(row("admin-token").contains("moved from a plain file"));
    assert!(row("backup-bucket").contains("not set"));
    assert!(
        r.out()
            .contains("makes a new value for: authelia-session\n"),
        "{}",
        r.out()
    );

    let r = client.run(&["credentials", "rotate", "authelia-session"], "");
    assert_eq!(r.code(), 0, "{}", *r.err());
    assert!(r.out().contains("restarted authelia-losos"), "{}", r.out());

    let r = client.run(&["credentials", "rotate", "admin-token"], "");
    assert_eq!(r.code(), 1, "the box's refusal is the answer");
    assert!(r.err().contains("cannot be made new"), "{}", r.err());

    // Never sent: a name that is not a name would walk the path.
    let calls = host.calls().lock().unwrap().len();
    let r = client.run(&["credentials", "rotate", "../setup/claim"], "");
    assert_eq!(r.code(), 1);
    assert_eq!(host.calls().lock().unwrap().len(), calls);
}
