//! An operator's terminal reaches the four paths with a sealed call, and
//! nothing else: the GitHub gate on tokens, the secrets, a read token, a
//! stolen token and revocation.

use losos_access::HostKey;

use super::common::{Edge, TenantSpec};
use super::{github::fake_github, host_key, operator_on, tokens_post, Terminal, SEAL_SCRIPT};

/// A token request for `owner`'s key with `scope`.
fn new_token(owner: &HostKey, scope: &str) -> serde_json::Value {
    serde_json::json!({"name": "laptop", "fingerprint": owner.fingerprint(), "scope": scope, "expiresInDays": 30})
}

/// The GitHub gate refuses everyone but the listed operator, and a key
/// that was not seeded; the operator gets a full and a read token.
async fn mint_tokens(edge: &Edge, owner: &HostKey, stranger: &HostKey) -> (String, String, String) {
    let path = "/operator/tokens";
    let full_req = new_token(owner, "full");
    assert_eq!(tokens_post(edge, path, None, full_req.clone()).await.0, 401);
    let nobody = tokens_post(edge, path, Some("gho_nobody"), full_req.clone()).await;
    assert_eq!(nobody.0, 401);
    let outsider = tokens_post(edge, path, Some("gho_stranger"), full_req.clone()).await;
    assert_eq!(outsider.0, 403);
    let (status, unseeded) = tokens_post(
        edge,
        path,
        Some("gho_matus"),
        serde_json::json!({"name": "x", "fingerprint": stranger.fingerprint(), "scope": "full", "expiresInDays": null}),
    )
    .await;
    assert_eq!(status, 400, "{unseeded}");
    let (status, made) = tokens_post(edge, path, Some("gho_matus"), full_req).await;
    assert_eq!(status, 200, "{made}");
    let full = made["token"].as_str().unwrap().to_string();
    let (_, made) = tokens_post(edge, path, Some("gho_matus"), new_token(owner, "read")).await;
    let read = made["token"].as_str().unwrap().to_string();
    let read_id = made["record"]["id"].as_str().unwrap().to_string();
    (full, read, read_id)
}

/// The overview, and a secret sealed from the script's stdin and nowhere
/// else; the script's refusal comes back sealed, with its words.
async fn secrets(term: &Terminal<'_>, edge: &Edge) {
    let null = serde_json::Value::Null;
    let overview = term.call("GET", "/overview", null.clone()).await.unwrap();
    assert_eq!(overview.status(), 200);
    assert_eq!(overview.body()["health"], true);
    assert_eq!(overview.body()["tenants"][0]["id"], "box-1");
    assert!(overview.body()["tenants"][0]["seenAgoSecs"].is_u64());
    let listed = term.call("GET", "/secrets", null.clone()).await.unwrap();
    assert_eq!(listed.body()[0]["name"], "usdc-rpc-base");
    assert_eq!(listed.body()[0]["sealed"], false);
    let value = serde_json::json!({"name": "usdc-rpc-base", "value": "https://base.example/v2/secret_value"});
    let set = term.call("POST", "/secrets", value).await.unwrap();
    assert_eq!(set.status(), 200, "{:?}", *set.body());
    assert_eq!(set.body()["sealed"], true);
    let sealed = std::fs::read_to_string(edge.dir().join("sealed-usdc-rpc-base")).unwrap();
    assert_eq!(sealed, "https://base.example/v2/secret_value");
    let args = std::fs::read_to_string(edge.dir().join("seal-args")).unwrap();
    assert!(
        !args.contains("secret_value"),
        "the value reached an argument: {args}"
    );
    let defer = std::fs::read_to_string(edge.dir().join("seal-defer")).unwrap();
    assert_eq!(defer.trim(), "losos-registrar.service");
    let listed = term.call("GET", "/secrets", null.clone()).await.unwrap();
    assert_eq!(listed.body()[0]["sealed"], true);
    assert_eq!(listed.body()[0]["updated"], 1_790_000_000);
    let bad = serde_json::json!({"name": "bad", "value": "x"});
    let bad = term.call("POST", "/secrets", bad).await.unwrap();
    assert_eq!(bad.status(), 400);
    assert!(bad.body()["error"].as_str().unwrap().contains("not shaped"));
    let reconcile = term.call("POST", "/reconcile", null.clone()).await.unwrap();
    assert_eq!(reconcile.status(), 200);
    // Nothing else is served, and a box's path is not an edge's.
    let other = term.call("GET", "/api/state", null).await.unwrap();
    assert_eq!(other.status(), 404);
}

/// The list shows both tokens without hashes; revoking one ends it.
async fn list_and_revoke(edge: &Edge, reader: &Terminal<'_>, fingerprint: &str, read_id: &str) {
    let (status, list) = tokens_post(
        edge,
        "/operator/tokens/list",
        Some("gho_matus"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, 200, "{list}");
    assert_eq!(list["tokens"].as_array().unwrap().len(), 2);
    assert!(list["tokens"][0].get("sha256").is_none());
    assert_eq!(list["hostKey"]["fingerprint"], fingerprint);
    let (status, _) = tokens_post(
        edge,
        "/operator/tokens/revoke",
        Some("gho_matus"),
        serde_json::json!({"id": read_id}),
    )
    .await;
    assert_eq!(status, 200);
    let gone = reader
        .call("GET", "/overview", serde_json::Value::Null)
        .await;
    assert_eq!(gone.unwrap_err().0, 401);
}

#[tokio::test]
async fn an_operator_reaches_the_four_paths_with_a_sealed_call() {
    let github = fake_github().await;
    let owner = HostKey::generate("Operator <op@example.com>").unwrap();
    let stranger = HostKey::generate("Stranger").unwrap();
    let public = owner.armored_public().to_string();
    let token = "t".repeat(64);
    let tenants = [TenantSpec::new("box-1", "box-1.example.test", &token)];
    let edge = Edge::start_custom("operator", &tenants, move |opts, dir| {
        operator_on(opts, dir, &public, SEAL_SCRIPT, github);
    })
    .await;
    let (status, _) = edge.register("box-1", "box-1.example.test", &token).await;
    assert_eq!(status, 200);
    // The host key is public; `losos login` pins it.
    let (fingerprint, server) = host_key(&edge).await;
    let (full, read, read_id) = mint_tokens(&edge, &owner, &stranger).await;
    let term = Terminal {
        edge: &edge,
        key: &owner,
        server: server.clone(),
        fingerprint: fingerprint.clone(),
        token: full.clone(),
    };
    secrets(&term, &edge).await;
    // A read token reads and writes nothing.
    let reader = Terminal {
        token: read,
        server: server.clone(),
        fingerprint: fingerprint.clone(),
        ..term
    };
    let null = serde_json::Value::Null;
    let seen = reader.call("GET", "/overview", null.clone()).await.unwrap();
    assert_eq!(seen.status(), 200);
    let refused = reader.call("POST", "/reconcile", null.clone()).await;
    assert_eq!(refused.unwrap_err().0, 403);
    // The right token signed by another key is refused before anything runs.
    let thief = Terminal {
        edge: &edge,
        key: &stranger,
        server,
        fingerprint: fingerprint.clone(),
        token: full,
    };
    assert_eq!(
        thief.call("GET", "/overview", null).await.unwrap_err().0,
        401
    );
    list_and_revoke(&edge, &reader, &fingerprint, &read_id).await;
}
