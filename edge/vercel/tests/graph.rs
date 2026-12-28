//! `POST /graphql` on the Vercel host: a box registers on one instance and
//! beats on another, built from nothing over the same store.

pub mod common;

use axum::http::Method;
use common::{call, host, TempDir, GOOD_TOKEN};
use losos_edge_vercel::{Host, MemStore};
use serde_json::{json, Value};
use std::sync::Arc;

/// One field as a box sends it: the status, the data and the errors.
async fn ask(host: &Arc<Host>, query: &str, input: Value, token: &str) -> (u16, Value) {
    let body = json!({
        "query": query,
        "variables": { "input": input },
        "extensions": { "appliance_id": "demo-box", "token": token },
    });
    let (status, text) = call(host, Method::POST, "/graphql", Some(&body.to_string())).await;
    let said = serde_json::from_str(&text).unwrap_or_else(|_| json!(text));
    (status, said)
}

fn register() -> (&'static str, Value) {
    (
        "mutation($input: RegisterInput!) { register(input: $input) { tunnel_port } }",
        json!({ "hostname": "demo.losos.example" }),
    )
}

fn heartbeat() -> (&'static str, Value) {
    (
        "mutation($input: HeartbeatInput!) { heartbeat(input: $input) { names candidates } }",
        json!({ "idle": true }),
    )
}

#[tokio::test]
async fn a_box_registers_on_one_host_and_beats_on_the_next() {
    let store = MemStore::default();
    let dir = TempDir::new();
    let first = host(&dir, Some(Box::new(store.clone()))).await;
    let (query, input) = heartbeat();
    let (status, said) = ask(&first, query, input.clone(), GOOD_TOKEN).await;
    assert_eq!(status, 200, "{said}");
    assert_eq!(said["errors"][0]["extensions"]["status"], 404, "{said}");

    let (enrol, hostname) = register();
    let (status, said) = ask(&first, enrol, hostname, GOOD_TOKEN).await;
    assert_eq!(status, 200, "{said}");
    let port = said["data"]["register"]["tunnel_port"].clone();
    assert!(port.is_number(), "{said}");
    drop(first);

    let dir = TempDir::new();
    let second = host(&dir, Some(Box::new(store))).await;
    let (status, said) = ask(&second, query, input, GOOD_TOKEN).await;
    assert_eq!(status, 200, "{said}");
    assert!(said.get("errors").is_none(), "{said}");
    let (_, shown) = call(&second, Method::GET, "/status", None).await;
    let shown: Value = serde_json::from_str(&shown).expect("JSON");
    assert_eq!(shown["tenants"][0]["id"], "demo-box", "{shown}");
    assert_eq!(shown["tenants"][0]["idle"], true, "{shown}");
}

#[tokio::test]
async fn a_wrong_token_is_refused_here_too() {
    let dir = TempDir::new();
    let host = host(&dir, Some(Box::new(MemStore::default()))).await;
    let wrong = "deadbeef".repeat(8);
    let (status, said) = ask(&host, "not a query {", json!({}), &wrong).await;
    assert_eq!(status, 401, "{said}");
    let (status, _) = call(&host, Method::GET, "/graphql", None).await;
    assert_eq!(status, 405);
}
