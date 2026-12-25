//! The escrow's releaser key: the edge makes it, seals it from stdin, and
//! shows only its address and what the chain says about it.

use axum::{Json, Router};
use losos_access::HostKey;

use super::common::{self, Edge, TenantSpec};
use super::{github::fake_github, host_key, operator_on, tokens_post, Terminal};

/// The seal script's stand-in for the releaser: `--list` reports whether
/// `sealed-usdc-releaser-key` exists, and a name writes stdin beside it.
fn releaser_seal_script() -> &'static str {
    r#"#!/bin/sh
dir=$(dirname "$0")
echo "$*" >> "$dir/seal-args"
if [ "$1" = "--list" ]; then
  if [ -f "$dir/sealed-usdc-releaser-key" ]; then
    printf 'usdc-releaser-key\t1\t1790000000\n'
  else
    printf 'usdc-releaser-key\t0\t\n'
  fi
  exit 0
fi
cat > "$dir/sealed-$1"
echo "$1: sealed"
"#
}

/// A chain that knows two things: the releaser's gas and the escrow's
/// `releaser()`, which the test points at whichever key it likes.
async fn releaser_chain(escrow_releaser: std::sync::Arc<std::sync::Mutex<String>>) -> String {
    use axum::extract::State;
    async fn rpc(
        State(releaser): State<std::sync::Arc<std::sync::Mutex<String>>>,
        Json(req): Json<serde_json::Value>,
    ) -> Json<serde_json::Value> {
        let result = match req["method"].as_str().unwrap_or("") {
            "eth_getBalance" => serde_json::json!("0x2386f26fc10000"),
            "eth_call" if req["params"][0]["data"] == "0x02691bcb" => {
                let address = releaser.lock().unwrap().clone();
                serde_json::json!(format!("0x000000000000000000000000{}", &address[2..]))
            }
            _ => serde_json::Value::Null,
        };
        Json(serde_json::json!({"jsonrpc": "2.0", "id": req["id"], "result": result}))
    }
    let app = Router::new()
        .route("/", axum::routing::post(rpc))
        .with_state(escrow_releaser);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

#[tokio::test]
async fn the_edge_makes_the_escrow_key_and_shows_only_its_address() {
    use losos_registrar::evm_tx::Releaser;

    let github = fake_github().await;
    let escrow_releaser =
        std::sync::Arc::new(std::sync::Mutex::new(format!("0x{}", "99".repeat(20))));
    let rpc_url = releaser_chain(escrow_releaser.clone()).await;
    let owner = HostKey::generate("Operator <op@example.com>").unwrap();
    let public = owner.armored_public().to_string();
    let edge = Edge::start_market_full(
        "operator-releaser",
        &[TenantSpec::new("seller-box", "seller.example", common::GOOD_TOKEN).with_market()],
        &rpc_url.clone(),
        &[("seller-box", false)],
        None,
        move |opts, dir| {
            operator_on(opts, dir, &public, releaser_seal_script(), github);
            let market = opts.market_mut().as_mut().expect("market on");
            market.usdc_mut().chains_mut()[0].set_pay(Some(format!("0x{}", "11".repeat(20))));
            market.usdc_mut().chains_mut()[0].set_treasury(format!("0x{}", "44".repeat(20)));
            // Where systemd would put the credential once the restarted
            // registrar loads it; read per request.
            market
                .usdc_mut()
                .set_releaser_file(Some(dir.path_str("sealed-usdc-releaser-key")));
        },
    )
    .await;

    let (fingerprint, server) = host_key(&edge).await;
    let new = |scope: &str| serde_json::json!({"name": "laptop", "fingerprint": owner.fingerprint(), "scope": scope, "expiresInDays": 30});
    let (_, full) = tokens_post(&edge, "/operator/tokens", Some("gho_matus"), new("full")).await;
    let (_, read) = tokens_post(&edge, "/operator/tokens", Some("gho_matus"), new("read")).await;
    let term = Terminal {
        edge: &edge,
        key: &owner,
        server: server.clone(),
        fingerprint,
        token: full["token"].as_str().unwrap().to_string(),
    };
    let reader = Terminal {
        token: read["token"].as_str().unwrap().to_string(),
        server,
        fingerprint: term.fingerprint.clone(),
        ..term
    };

    // No key yet: no address, and nothing to ask the chain about.
    let before = reader
        .call("GET", "/escrow/releaser", serde_json::Value::Null)
        .await
        .unwrap();
    assert_eq!(before.status(), 200, "{:?}", *before.body());
    assert!(before.body()["address"].is_null());
    assert_eq!(before.body()["networks"][0]["network"], "base-sepolia");
    assert!(before.body()["networks"][0]["balanceWei"].is_null());

    // A key cannot be handed in, and a read token cannot make one.
    let pasted = term
        .call(
            "POST",
            "/secrets",
            serde_json::json!({"name": "usdc-releaser-key", "value": "ab".repeat(32)}),
        )
        .await
        .unwrap();
    assert_eq!(pasted.status(), 400);
    assert_eq!(
        reader
            .call("POST", "/escrow/releaser", serde_json::Value::Null)
            .await
            .unwrap_err()
            .0,
        403
    );

    // The edge makes it, seals it from stdin, and answers its address.
    let made = term
        .call("POST", "/escrow/releaser", serde_json::Value::Null)
        .await
        .unwrap();
    assert_eq!(made.status(), 200, "{:?}", *made.body());
    let first = made.body()["address"].as_str().unwrap().to_string();
    let sealed = std::fs::read_to_string(edge.dir().join("sealed-usdc-releaser-key")).unwrap();
    assert_eq!(Releaser::from_hex(&sealed).unwrap().address_hex(), first);
    assert!(
        !made.body().to_string().contains(&sealed),
        "the key came back"
    );
    let args = std::fs::read_to_string(edge.dir().join("seal-args")).unwrap();
    assert!(!args.contains(&sealed), "the key reached an argument");
    chain_side(&term, &reader, &first, &escrow_releaser).await;
}

/// A second key takes `replace`; the chain side shows the releaser's gas
/// and whether the escrow takes orders from it yet.
async fn chain_side(
    term: &Terminal<'_>,
    reader: &Terminal<'_>,
    first: &str,
    escrow_releaser: &std::sync::Mutex<String>,
) {
    // A second one would orphan the first; it takes `replace`.
    let again = term
        .call("POST", "/escrow/releaser", serde_json::Value::Null)
        .await
        .unwrap();
    assert_eq!(again.status(), 409);

    // The chain side: gas, and whether the escrow takes orders from it yet.
    let shown = reader
        .call("GET", "/escrow/releaser", serde_json::Value::Null)
        .await
        .unwrap();
    assert_eq!(shown.body()["address"], first);
    let row = &shown.body()["networks"][0];
    assert_eq!(row["balanceWei"], "10000000000000000");
    assert_eq!(row["escrowAgrees"], false);
    *escrow_releaser.lock().unwrap() = first.to_string();
    let shown = reader
        .call("GET", "/escrow/releaser", serde_json::Value::Null)
        .await
        .unwrap();
    assert_eq!(shown.body()["networks"][0]["escrowAgrees"], true);

    let replaced = term
        .call(
            "POST",
            "/escrow/releaser",
            serde_json::json!({"replace": true}),
        )
        .await
        .unwrap();
    assert_eq!(replaced.status(), 200);
    assert_eq!(replaced.body()["replaced"], true);
    assert_ne!(replaced.body()["address"], first);
}
