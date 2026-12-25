//! The edge as a way out, both ways.

use losos_registrar::exit::ExitOpts;
use serde_json::json;

use crate::common::{Edge, TenantSpec, GOOD_TOKEN};
use crate::twin::Twin;

/// Standard base64 of 32 bytes, the shape of a `WireGuard` key.
fn key() -> String {
    format!("{}QUE=", "QUFB".repeat(10))
}

async fn start(tag: &str, onion: bool) -> Edge {
    let tenants = [TenantSpec::new("laptop", "laptop.losos.cfd", GOOD_TOKEN)];
    let edge = Edge::start_custom(tag, &tenants, move |opts, dir| {
        std::fs::create_dir_all(dir.join("exit")).expect("the exit's folder");
        std::fs::write(dir.join("server.pub"), key()).expect("the server's key");
        std::fs::write(dir.join("hostname"), "abcdef.onion\n").expect("the onion name");
        opts.set_exit(Some(
            ExitOpts::build()
                .dir(dir.path_str("exit"))
                .subnet(("10.99.0.0".parse().expect("an address"), 24))
                .endpoint("edge.example.test:51820".to_string())
                .public_key_file(dir.path_str("server.pub"))
                .onion_file(onion.then(|| dir.path_str("hostname")))
                .onion_port(1080)
                .done(),
        ));
    })
    .await;
    // The operator lets the laptop out.
    let row = json!({ "laptop": {
        "hostname": "laptop.losos.cfd",
        "token_file": edge.token_path("laptop"),
        "exit": true,
    }});
    std::fs::write(edge.tenants_path(), row.to_string()).expect("the whitelist");
    edge
}

#[tokio::test]
async fn a_computer_enrols_and_leaves() {
    for onion in [false, true] {
        let edge = start("graph-exit", onion).await;
        let laptop = Twin::new(&edge, "laptop", GOOD_TOKEN);
        let ask = json!({ "public_key": key() });
        let (status, enrolled) = laptop.same_but("/exit", ask, &["socks_password"]).await;
        assert_eq!(status, 200, "{enrolled}");
        assert_eq!(enrolled.get("onion").is_some(), onion, "{enrolled}");
        assert_eq!(enrolled["address"], "10.99.0.2/32");

        let with_psk = json!({ "public_key": key(), "preshared_key": key() });
        let (_, enrolled) = laptop
            .same_but("/exit", with_psk, &["socks_password"])
            .await;
        assert_eq!(enrolled["preshared"], true);
        let refused = laptop.same("/exit", json!({ "public_key": "nope" })).await;
        assert_eq!(refused.0, 400);
        assert_eq!(laptop.same("/exit/leave", json!({})).await.0, 204);
        edge.shutdown().await;
    }
}

#[tokio::test]
async fn an_edge_that_is_no_exit_says_so() {
    let tenants = [TenantSpec::new("laptop", "laptop.losos.cfd", GOOD_TOKEN)];
    let edge = Edge::start("graph-no-exit", &tenants).await;
    let laptop = Twin::new(&edge, "laptop", GOOD_TOKEN);
    let refused = laptop.same("/exit", json!({ "public_key": key() })).await;
    assert_eq!(refused.0, 403);
    edge.shutdown().await;
}
