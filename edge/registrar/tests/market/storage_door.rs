//! The backup door: who gets through it, and what reaches the server.

use base64::Engine as _;
use serde_json::{json, Value};

use super::common::{Edge, Mesh, GOOD_TOKEN, OTHER_TOKEN};
use super::shop::Shop;
use super::{auth, buy_paid, with};

/// A restic request at the door, with Basic credentials.
async fn door(edge: &Edge, path: &str, creds: Option<(&str, &str)>) -> (u16, String) {
    let mut request = edge
        .client()
        .get(format!("{}/market/storage/{path}", edge.base()));
    if let Some((user, secret)) = creds {
        request = request.basic_auth(user, Some(secret));
    }
    let response = request.send().await.expect("request reaches the registrar");
    let status = response.status().as_u16();
    (status, response.text().await.unwrap_or_default())
}

fn key_of(secret: &str) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA256, secret.as_bytes());
    losos_registrar::identity::to_hex(digest.as_ref())
}

fn set(id: &str, token: &str, order: &str, key: &str) -> Value {
    with(auth(id, token), json!({ "order_id": order, "door": key }))
}

#[tokio::test]
async fn the_door_opens_with_the_buyers_key_alone() {
    let shop = Shop::open("storage-door", true).await;
    let edge = shop.edge();
    let order = &buy_paid(edge, shop.net(), "storage", 5).await;
    shop.delivered().await;
    let secret = "a secret only the recovery code makes";
    let config = format!("{order}/config");

    // No key yet: nobody gets in, whatever they send.
    assert_eq!(door(edge, &config, None).await.0, 401);
    assert_eq!(door(edge, &config, Some((order, secret))).await.0, 401);

    // Only the buyer sets the key.
    for (id, token, status) in [
        ("seller-box", GOOD_TOKEN, 404),
        ("buyer-box", "wrong", 401),
        ("buyer-box", OTHER_TOKEN, 204),
    ] {
        let ask = set(id, token, order, &key_of(secret));
        let answer = edge.post("/market/storage-door", ask).await;
        assert_eq!(answer.0, status, "{id}: {}", answer.1);
    }

    // A wrong key, the key on another order's path, and a path that is not
    // restic's are refused before anything reaches the server.
    for (path, user, secret, status) in [
        (&*config, &**order, "guess", 401),
        ("ord_00/config", "ord_00", secret, 401),
        (&*format!("{order}/admin"), &**order, secret, 404),
    ] {
        assert_eq!(door(edge, path, Some((user, secret))).await.0, status);
    }
    let reached = |path: &str| {
        let asked = shop.mesh().asked();
        let found = asked.iter().find(|head| head.starts_with(path)).cloned();
        found
    };
    assert_eq!(reached("GET /config"), None);
    assert_eq!(reached("GET /admin"), None);

    let answer = door(edge, &config, Some((order, secret))).await;
    assert_eq!(answer, (200, "stub\n".to_string()));
    // The server is signed in to as the edge; the buyer's secret stays here.
    let head = reached("GET /config").expect("forwarded");
    let (_, signed) = head.split_once("Basic ").expect("signed in");
    let engine = base64::engine::general_purpose::STANDARD;
    let signed = engine.decode(signed.lines().next().expect("a line"));
    let signed = String::from_utf8(signed.expect("base64")).expect("text");
    let password = signed.strip_prefix("edge:").expect("the edge's user");
    assert!(
        password.len() == 64 && password != secret,
        "forwarded edge credential must be a non-secret 64-char value"
    );

    shop.mesh().answer(false);
    let (status, body) = door(edge, &config, Some((order, secret))).await;
    assert_eq!(status, 503, "{body}");
    shop.close().await;
}

#[tokio::test]
async fn the_door_of_a_lapsed_order_is_shut_for_its_buyer_too() {
    let mesh = Mesh::start(true).await;
    mesh.engine()
        .state()
        .set_services(vec![Shop::lapsed_service()]);
    let secret = "a secret only the recovery code makes";
    let ledger = Shop::lapsed("made", &key_of(secret));
    let shop = Shop::on("storage-door-lapsed", mesh, &ledger, None).await;
    let path = "ord_01d/config";
    assert_eq!(
        door(shop.edge(), path, Some(("ord_01d", secret))).await.0,
        401
    );
    let ask = set("buyer-box", OTHER_TOKEN, "ord_01d", &key_of("another"));
    let answer = shop.edge().post("/market/storage-door", ask).await;
    assert_eq!(answer.0, 404, "{}", answer.1);
    // Its password goes with the server.
    let forgotten = || {
        let raw = std::fs::read(shop.edge().dir().join("market-test.json"));
        let ledger: Value = serde_json::from_slice(&raw.unwrap_or_default()).unwrap_or_default();
        ledger["orders"].is_object() && ledger["doors"]["ord_01d"].is_null()
    };
    assert!(shop.edge().wait_for(forgotten).await);
    shop.close().await;
}
