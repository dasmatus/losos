//! The edge's terminal routes end to end (`docs/edge-terminal.md`): tokens
//! made behind the GitHub gate, calls sealed as `losos` seals them, and the
//! seal script handed each value on its stdin.

pub mod common;

use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use common::Edge;
use losos_access::{open_answer, seal_request, Answer, HostKey, Keyring, Request, SeededKey};
use losos_registrar::operator::OperatorOpts;

#[path = "operator/four_paths.rs"]
mod four_paths;
#[path = "operator/releaser.rs"]
mod releaser;

/// The listed operator's id in `operators.json`.
const MATUS_ID: u64 = 330_471_626;

async fn fake_github() -> String {
    let app = Router::new().route(
        "/user",
        get(|headers: HeaderMap| async move {
            let auth = headers
                .get("authorization")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");
            match auth.strip_prefix("Bearer ") {
                Some("gho_matus") => {
                    Json(serde_json::json!({"id": MATUS_ID, "login": "dasmatus"})).into_response()
                }
                Some("gho_stranger") => {
                    Json(serde_json::json!({"id": 42, "login": "stranger"})).into_response()
                }
                _ => StatusCode::UNAUTHORIZED.into_response(),
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

/// A stand-in for `losos-seal-credential`: `--list` prints the two rows,
/// a name reads the value from stdin into `sealed-<name>` beside it and
/// records its arguments, and `bad` fails the way a shape check does.
const SEAL_SCRIPT: &str = r#"#!/bin/sh
dir=$(dirname "$0")
echo "$*" >> "$dir/seal-args"
echo "$LOSOS_SEAL_DEFER" > "$dir/seal-defer"
if [ "$1" = "--list" ]; then
  if [ -f "$dir/sealed-usdc-rpc-base" ]; then
    printf 'usdc-rpc-base\t1\t1790000000\n'
  else
    printf 'usdc-rpc-base\t0\t\n'
  fi
  printf 'usdc-releaser-key\t0\t\n'
  exit 0
fi
if [ "$1" = "bad" ]; then
  echo "losos-seal-credential: bad is not shaped like one; nothing was sealed" >&2
  exit 1
fi
cat > "$dir/sealed-$1"
echo "$1: sealed"
"#;

struct Terminal<'a> {
    edge: &'a Edge,
    key: &'a HostKey,
    server: SeededKey,
    fingerprint: String,
    token: String,
}

fn nonce() -> String {
    use std::io::Read;
    let mut b = [0u8; 16];
    std::fs::File::open("/dev/urandom")
        .unwrap()
        .read_exact(&mut b)
        .unwrap();
    losos_registrar::identity::to_hex(&b)
}

impl Terminal<'_> {
    /// Seal and send one call. `Ok` the opened answer, `Err` a plain refusal.
    async fn call(
        &self,
        method: &str,
        path: &str,
        body: serde_json::Value,
    ) -> Result<Answer, (u16, String)> {
        let n = nonce();
        let req = Request {
            v: 1,
            host: self.fingerprint.clone(),
            token: self.token.clone(),
            method: method.into(),
            path: path.into(),
            ts: losos_access::now_secs(),
            nonce: n.clone(),
            body,
        };
        let sealed = seal_request(self.key, &self.server, &req).unwrap();
        let resp = self
            .edge
            .client
            .post(format!("{}/operator/call", self.edge.base))
            .header("Content-Type", "application/pgp-encrypted")
            .body(sealed)
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        let sealed_answer = resp
            .headers()
            .get("content-type")
            .is_some_and(|v| v == "application/pgp-encrypted");
        let text = resp.text().await.unwrap();
        if !sealed_answer {
            return Err((status, text));
        }
        let answer = open_answer(self.key, &self.server, text.as_bytes()).unwrap();
        assert_eq!(status, answer.status, "the outer status is the inner one");
        assert_eq!(answer.nonce, n);
        Ok(answer)
    }
}

async fn tokens_post(
    edge: &Edge,
    path: &str,
    github: Option<&str>,
    body: serde_json::Value,
) -> (u16, serde_json::Value) {
    let mut req = edge.client.post(format!("{}{path}", edge.base)).json(&body);
    if let Some(t) = github {
        req = req.bearer_auth(t);
    }
    let resp = req.send().await.unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    (
        status,
        serde_json::from_str(&text).unwrap_or(serde_json::Value::String(text)),
    )
}

#[tokio::test]
async fn an_edge_without_access_serves_no_terminal() {
    let edge = Edge::start("no-operator", &[]).await;
    for (path, get) in [("/operator/host-key", true), ("/operator/call", false)] {
        let req = if get {
            edge.client.get(format!("{}{path}", edge.base))
        } else {
            edge.client.post(format!("{}{path}", edge.base)).body("x")
        };
        assert_eq!(req.send().await.unwrap().status().as_u16(), 404, "{path}");
    }
}

/// Turn on the operator's routes in `opts`, with `public` as the one
/// access key and `script` standing in for the seal script.
fn operator_on(
    opts: &mut losos_registrar::opts::ServeOpts,
    dir: &common::TempDir,
    public: &str,
    script: &str,
    github: String,
) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(dir.join("edge-access-keys.asc"), public).unwrap();
    let path = dir.join("seal");
    std::fs::write(&path, script).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    opts.github_api_url = github;
    opts.operator = Some(OperatorOpts {
        access_dir: dir.path_str("access"),
        keys_file: dir.path_str("edge-access-keys.asc"),
        seal_script: Some(dir.path_str("seal")),
        systemd_run: None,
    });
}

/// The edge's public host key: its fingerprint and the key itself.
async fn host_key(edge: &Edge) -> (String, SeededKey) {
    let hk: serde_json::Value = edge
        .client
        .get(format!("{}/operator/host-key", edge.base))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let server = Keyring::parse(hk["publicKey"].as_str().unwrap())
        .unwrap()
        .keys()[0]
        .clone();
    (hk["fingerprint"].as_str().unwrap().to_string(), server)
}
