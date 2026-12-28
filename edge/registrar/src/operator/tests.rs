use super::*;
use losos_access::Request;

fn opened(method: &str, path: &str, body: serde_json::Value) -> Opened {
    let key = HostKey::generate("t").unwrap();
    Opened::new(
        key.as_seeded().unwrap(),
        Request::build()
            .v(1)
            .host(String::new())
            .token(String::new())
            .method(method.into())
            .path(path.into())
            .ts(0)
            .nonce(String::new())
            .body(body)
            .done(),
    )
}

#[test]
fn the_four_paths_and_nothing_else() {
    assert_eq!(
        route(&opened("GET", "/overview", serde_json::Value::Null)),
        Ok(Call::Overview)
    );
    assert_eq!(
        route(&opened("GET", "/secrets", serde_json::Value::Null)),
        Ok(Call::ListSecrets)
    );
    assert_eq!(
        route(&opened("POST", "/reconcile", serde_json::Value::Null)),
        Ok(Call::Reconcile)
    );
    assert_eq!(
        route(&opened(
            "POST",
            "/secrets",
            serde_json::json!({"name": "usdc-rpc-base", "value": "https://base.example/x"})
        )),
        Ok(Call::SetSecret {
            name: "usdc-rpc-base".into(),
            value: "https://base.example/x".into()
        })
    );
    assert_eq!(
        route(&opened("DELETE", "/secrets", serde_json::Value::Null))
            .unwrap_err()
            .status,
        405
    );
    assert_eq!(
        route(&opened("GET", "/api/state", serde_json::Value::Null))
            .unwrap_err()
            .status,
        404
    );
    for bad in [
        serde_json::json!({"name": "../etc", "value": "x"}),
        serde_json::json!({"name": "-x", "value": "x"}),
        serde_json::json!({"name": "ok", "value": ""}),
        serde_json::json!({"name": "ok", "value": "a\u{0}b"}),
        serde_json::json!({"name": "ok", "value": "x", "extra": 1}),
    ] {
        assert_eq!(
            route(&opened("POST", "/secrets", bad)).unwrap_err().status,
            400
        );
    }
}

#[test]
fn the_releaser_is_made_here_never_sent() {
    assert_eq!(
        route(&opened("GET", "/escrow/releaser", serde_json::Value::Null)),
        Ok(Call::Releaser)
    );
    assert_eq!(
        route(&opened("POST", "/escrow/releaser", serde_json::Value::Null)),
        Ok(Call::NewReleaser { replace: false })
    );
    assert_eq!(
        route(&opened(
            "POST",
            "/escrow/releaser",
            serde_json::json!({"replace": true})
        )),
        Ok(Call::NewReleaser { replace: true })
    );
    assert_eq!(
        route(&opened(
            "DELETE",
            "/escrow/releaser",
            serde_json::Value::Null
        ))
        .unwrap_err()
        .status,
        405
    );
    assert_eq!(
        route(&opened(
            "POST",
            "/escrow/releaser",
            serde_json::json!({"key": "0x01"})
        ))
        .unwrap_err()
        .status,
        400
    );
    // A key typed or pasted in would have existed somewhere else first.
    assert_eq!(
        route(&opened(
            "POST",
            "/secrets",
            serde_json::json!({"name": RELEASER_SECRET, "value": "ab".repeat(32)})
        ))
        .unwrap_err()
        .status,
        400
    );
}

#[test]
fn the_list_lines_become_rows() {
    let rows = parse_list("usdc-rpc-base\t1\t1790000000\nusdc-releaser-key\t0\t\nnot a line\n");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["name"], "usdc-rpc-base");
    assert_eq!(rows[0]["sealed"], true);
    assert_eq!(rows[0]["updated"], 1_790_000_000);
    assert_eq!(rows[1]["sealed"], false);
    assert!(rows[1]["updated"].is_null());
}
