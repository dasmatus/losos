//! The terminal's tokens through `/api/access/call`: a read-only one reads
//! with GET, and none reaches the token routes by way of a field.

use losos_access::{open_answer, HostKey, Keyring, Request, Seal, SeededKey};
use serde_json::{json, Value};

use super::daemon::Daemon;

/// A box with one seeded key, and a token of `scope` for it.
struct Terminal {
    daemon: Daemon,
    owner: HostKey,
    server: SeededKey,
    token: String,
    sent: u32,
}

impl Terminal {
    fn start(scope: &str, person: Option<&str>) -> Terminal {
        let owner = HostKey::generate("Owner <owner@example.com>").unwrap();
        let daemon = Daemon::start("127.0.0.1:1", owner.armored_public());
        let host = daemon
            .send("GET", "/api/access/host-key", &[], "")
            .into_body();
        let ring = Keyring::parse(host["publicKey"].as_str().unwrap()).unwrap();
        let server = ring.keys()[0].clone();
        let input = json!({ "name": "laptop", "fingerprint": owner.fingerprint(), "scope": scope, "expiresInDays": 9 });
        let spare = daemon.spare();
        let mut headers = vec![("Authorization", &*spare)];
        headers.extend(person.map(|name| ("X-Losos-As", name)));
        let made = daemon.send("POST", "/api/access/tokens", &headers, &input.to_string());
        let token = made.body()["token"].as_str().unwrap().to_string();
        Terminal {
            daemon,
            owner,
            server,
            token,
            sent: 0,
        }
    }

    /// The status and the body of one sealed call.
    fn call(&mut self, method: &str, path: &str, body: Value) -> (u16, Value) {
        self.sent += 1;
        let request = Request::build()
            .v(1)
            .host(self.server.fingerprint().clone())
            .token(self.token.clone())
            .method(method.into())
            .path(path.into())
            .ts(losos_access::now_secs())
            .nonce(format!("{:032x}", self.sent))
            .body(body)
            .done();
        let sealed = Seal::seal_request(&self.owner, &self.server, &request).unwrap();
        let kind = [("Content-Type", "application/pgp-encrypted")];
        let reply = self.daemon.send("POST", "/api/access/call", &kind, &sealed);
        let Some(armored) = reply.body().as_str() else {
            return (reply.status(), reply.into_body());
        };
        let answer = open_answer(&self.owner, &self.server, armored.as_bytes()).unwrap();
        (answer.status(), answer.into_body())
    }
}

#[test]
fn a_read_only_token_asks_with_get_and_changes_nothing() {
    let mut terminal = Terminal::start("read", Some("eva"));
    let read = Daemon::looking(
        "{ whoami { name } peopleList { standalone } accessTokens { __typename } }",
    );
    let (status, body) = terminal.call("GET", &read, Value::Null);
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["whoami"]["name"], "eva");
    let refused = body["errors"].as_array().unwrap();
    assert_eq!(refused.len(), 2, "{body}");
    assert!(refused.iter().all(|e| e["extensions"]["status"] == 403));

    let set = r#"mutation { picturesSettingsSet(input: { blur: "never" }) { blur } }"#;
    let (status, _) = terminal.call("GET", &Daemon::looking(set), Value::Null);
    assert_eq!(status, 405);
    let (status, _) = terminal.call("POST", "/api/graphql", json!({ "query": set }));
    assert_eq!(status, 403);
}

#[test]
fn no_token_reaches_the_token_routes_through_a_field() {
    let mut terminal = Terminal::start("full", None);
    let fingerprint = terminal.owner.fingerprint().to_string();
    let make =
        "mutation($input: AccessTokenInput!) { again: accessTokenCreate(input: $input) { token } }";
    let input = json!({ "name": "more", "fingerprint": fingerprint, "scope": "full" });
    let asked = json!({ "query": make, "variables": { "input": input } });
    let (status, body) = terminal.call("POST", "/api/graphql", asked);
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["again"], Value::Null, "{body}");
    let error = &body["errors"][0];
    assert_eq!(error["message"], "a terminal token does not reach this");
    assert_eq!(error["extensions"]["status"], 403);

    let read = json!({ "query": "{ accessTokens { __typename } whoami { spareKey } }" });
    let (_, body) = terminal.call("POST", "/api/graphql", read);
    assert_eq!(body["data"]["accessTokens"], Value::Null, "{body}");
    assert_eq!(body["data"]["whoami"]["spareKey"], true, "{body}");

    // The same fields, asked in the web UI's place, do reach them.
    let spare = terminal.daemon.spare();
    let view = "{ accessTokens { tokens { name } } }";
    let view = terminal.daemon.ask(&[("Authorization", &spare)], view);
    let tokens = &view.body()["data"]["accessTokens"]["tokens"];
    assert_eq!(tokens, &json!([{ "name": "laptop" }]), "{view:?}");
}
