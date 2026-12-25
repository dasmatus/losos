use super::{Clients, GrantType};
use alloc::string::ToString;
use alloc::{format, vec};
use serde_json::json;

fn terminal() -> serde_json::Value {
    json!({ "id": "losos-tui", "name": "LosOS terminal",
        "grants": ["urn:ietf:params:oauth:grant-type:device_code", "refresh_token"],
        "scopes": ["openid", "offline_access"],
        "access_seconds": 3600, "refresh_seconds": 2_592_000 })
}

fn parse(clients: &[serde_json::Value]) -> anyhow::Result<Clients> {
    Clients::parse(&json!({ "clients": clients }).to_string(), &|path| {
        anyhow::bail!("reading {path}")
    })
}

#[test]
fn a_public_client_parses() {
    let clients = parse(&[terminal()]).expect("valid");
    let tui = clients.get("losos-tui").expect("listed");
    assert!(tui.allows(GrantType::RefreshToken) && !tui.introspect);
    assert_eq!((tui.access_seconds, tui.refresh_seconds), (3600, 2_592_000));
    assert!(clients.get("lososd").is_none());
}

#[test]
fn a_clients_secret_comes_from_the_reader() {
    let text = json!({ "clients": [{ "id": "lososd", "name": "lososd",
        "introspect": true, "secret_digest_file": "/x" }] })
    .to_string();
    let read = Clients::parse(&text, &|path| {
        assert_eq!(path, "/x");
        Ok(format!("{}\n", "0a".repeat(32)))
    })
    .expect("valid");
    let lososd = read.get("lososd").expect("listed");
    assert!(lososd.introspect && lososd.secret.is_some());
    let refused =
        Clients::parse(&text, &|path| anyhow::bail!("reading {path}")).expect_err("no digest");
    assert_eq!(format!("{refused:#}"), "client \"lososd\": reading /x");
}

#[test]
fn a_file_that_breaks_a_rule_is_refused() {
    let with = |key: &str, value: serde_json::Value| {
        let mut client = terminal();
        client[key] = value;
        client
    };
    let broken = [
        vec![],
        vec![terminal(), terminal()],
        vec![with("id", json!("Losos TUI"))],
        vec![with("grants", json!(["password"]))],
        vec![with("grants", json!(["refresh_token"]))],
        vec![with("scopes", json!(["openid"]))],
        vec![with("access_seconds", json!(10))],
        vec![with("refresh_seconds", json!(10))],
        vec![with("secret_digest_file", json!("/x"))],
        vec![with("colour", json!("red"))],
        vec![with("vouches_for", json!(["losos-companion"]))],
        vec![json!({ "id": "lososd", "name": "lososd", "introspect": true })],
    ];
    for clients in broken {
        assert!(parse(&clients).is_err(), "{clients:?}");
    }
}
