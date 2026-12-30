//! The gateway's own settings, which only the manage API changes: no key,
//! no settings; with it, an uplink is set and cleared and an enrolled box
//! is forgotten.

use losos_registrar::opts::ManageOpts;
use reqwest::Method;
use serde_json::{json, Value};

#[path = "admins.rs"]
mod admins;
#[path = "people.rs"]
mod people;

use super::common::{self, Edge};
use super::{get, key};

fn uplink_path() -> &'static str {
    "/manage/api/gateway/uplink"
}
fn newbox_path() -> &'static str {
    "/manage/api/gateway/boxes/newbox"
}

/// One call to the manage API, signed with `key` when there is one.
async fn send(
    edge: &Edge,
    method: Method,
    path: &str,
    key: Option<&str>,
    body: Option<Value>,
) -> (u16, String) {
    let mut req = edge
        .client()
        .request(method, format!("{}{path}", edge.base()));
    if let Some(k) = key {
        req = req.bearer_auth(k);
    }
    if let Some(b) = body {
        req = req.json(&b);
    }
    let resp = req.send().await.unwrap();
    (resp.status().as_u16(), resp.text().await.unwrap())
}

/// The gateway view, read with the key.
async fn view(edge: &Edge, key: &str) -> Value {
    let (status, body) = get(edge, "/manage/api/gateway", Some(key)).await;
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

/// No key, no uplink; a malformed row is refused and writes nothing; a
/// good one is written with its token beside it.
async fn uplink_set(edge: &Edge, key: &str) {
    let uplink = json!({
        "id": "acme",
        "token": "hub-token",
        "registrarUrl": "https://register.example.test",
        "tunnelEndpoint": "relay.example.test:2333",
    });
    assert_eq!(get(edge, "/manage/api/gateway", None).await.0, 401);
    let unsigned = send(edge, Method::PUT, uplink_path(), None, Some(uplink.clone())).await;
    assert_eq!(unsigned.0, 401);
    assert!(!edge.dir().join("edge/uplink.json").exists());
    let v = view(edge, key).await;
    assert!(v["uplink"]["set"].is_null(), "{v}");
    assert_eq!(v["enrolled"], json!([]));
    let mut bad = uplink.clone();
    bad["tunnelEndpoint"] = "relay".into();
    let (status, body) = send(edge, Method::PUT, uplink_path(), Some(key), Some(bad)).await;
    assert_eq!(status, 400, "{body}");
    assert!(!edge.dir().join("edge/uplink.json").exists());
    let (status, body) = send(edge, Method::PUT, uplink_path(), Some(key), Some(uplink)).await;
    assert_eq!(status, 200, "{body}");
    let file: Value =
        serde_json::from_slice(&std::fs::read(edge.dir().join("edge/uplink.json")).unwrap())
            .unwrap();
    assert_eq!(file["id"], "acme");
    let token = std::fs::read_to_string(edge.dir().join("edge/uplink.token")).unwrap();
    assert_eq!(token, "hub-token");
    let v = view(edge, key).await;
    assert_eq!(
        v["uplink"]["set"]["registrarUrl"], "https://register.example.test",
        "{v}"
    );
}

/// An unknown box enrols on first contact, and the page forgets it.
async fn box_forgotten(edge: &Edge, key: &str) {
    let (status, body) = edge
        .register("newbox", "newbox.example.test", common::GOOD_TOKEN)
        .await;
    assert_eq!(status, 200, "{body}");
    let v = view(edge, key).await;
    assert_eq!(v["enrolled"], json!(["newbox"]), "{v}");
    assert_eq!(
        send(edge, Method::DELETE, newbox_path(), None, None)
            .await
            .0,
        401
    );
    let (status, body) = send(edge, Method::DELETE, newbox_path(), Some(key), None).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        send(edge, Method::DELETE, newbox_path(), Some(key), None)
            .await
            .0,
        404
    );
}

#[tokio::test]
async fn the_gateway_is_set_up_from_the_page_with_the_key() {
    let edge = Edge::start_custom("manage-gateway", &[], |opts, dir| {
        opts.set_manage(Some(
            ManageOpts::build()
                .key_file(dir.path_str("manage-key"))
                .ui_dir(None)
                .traefik_metrics(None)
                .done(),
        ));
        opts.set_enrol_dir(Some(dir.path_str("enrolled")));
        opts.set_uplink(Some(
            losos_registrar::relay::UplinkOpts::build()
                .file(dir.path_str("edge/uplink.json"))
                .tunnel_config(dir.path_str("uplink-tunnel.json"))
                .interval(std::time::Duration::from_hours(1))
                .done(),
        ));
    })
    .await;
    let key = key(&edge);
    uplink_set(&edge, &key).await;
    box_forgotten(&edge, &key).await;
    // Cleared: the file, its tokens and the rendered tunnel config go.
    std::fs::write(
        edge.dir().join("uplink-tunnel.json"),
        r#"{"remote":"relay.example.test:2333","pin":"","services":{}}"#,
    )
    .unwrap();
    let (status, body) = send(&edge, Method::DELETE, uplink_path(), Some(&key), None).await;
    assert_eq!(status, 200, "{body}");
    assert!(!edge.dir().join("edge/uplink.json").exists());
    assert!(!edge.dir().join("edge/uplink.token").exists());
    assert!(!edge.dir().join("uplink-tunnel.json").exists());
    edge.shutdown().await;
}
