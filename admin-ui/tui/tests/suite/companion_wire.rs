//! What the companion's calls look like on the wire: a bare HTTP box that
//! writes down each request and answers from a list.

use std::sync::{Arc, Mutex};

use losos::agents::companion::{self, Companion};
use losos::keychain::MemoryKeychain;
use losos::vault::{HostKind, HostRecord, Vault};
use serde_json::{json, Value};

use crate::common::Client;

/// One request: its body, and the confirmation it carried.
type Asked = (String, Option<String>);

/// A box that answers each question with `answers`' next, then the last one.
#[derive(losos_fields::Fields)]
#[fields(get(client))]
pub(crate) struct Bare {
    url: String,
    asked: Arc<Mutex<Vec<Asked>>>,
    client: Client,
    keychain: Arc<MemoryKeychain>,
    home: tempfile::TempDir,
}

impl Bare {
    pub(crate) fn new(answers: Vec<(u16, Value)>) -> Bare {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let url = format!("http://{}", server.server_addr().to_ip().unwrap());
        let asked = Arc::new(Mutex::new(Vec::new()));
        let seen = asked.clone();
        std::thread::spawn(move || {
            for (at, mut request) in server.incoming_requests().enumerate() {
                let mut body = String::new();
                request.as_reader().read_to_string(&mut body).unwrap();
                let confirm = request
                    .headers()
                    .iter()
                    .find(|header| header.field.equiv("X-Losos-Confirm"))
                    .map(|header| header.value.to_string());
                seen.lock().unwrap().push((body, confirm));
                let (status, answer) = &answers[at.min(answers.len() - 1)];
                let answer = tiny_http::Response::from_string(answer.to_string());
                request.respond(answer.with_status_code(*status)).unwrap();
            }
        });
        let home = tempfile::tempdir().unwrap();
        let keychain = Arc::new(MemoryKeychain::new());
        let mut client = Client::with(keychain.clone());
        let at = home.path().display().to_string();
        client
            .set("HOME", &at)
            .set("XDG_CONFIG_HOME", &format!("{at}/.config"))
            .set("XDG_DATA_HOME", &format!("{at}/.local/share"))
            .set("PATH", &at)
            .set("LOSOS_SELF", "/opt/losos/bin/losos");
        let bare = Bare {
            url,
            asked,
            client,
            keychain,
            home,
        };
        companion::put(bare.keychain.as_ref(), &bare.companion()).unwrap();
        bare
    }

    /// The documents it was asked, in order.
    pub(crate) fn documents(&self) -> Vec<String> {
        let asked = self.asked.lock().unwrap();
        let sent = asked.iter().map(|(body, _)| body);
        sent.map(|body| serde_json::from_str::<Value>(body).unwrap())
            .map(|body| body["query"].as_str().unwrap_or_default().to_string())
            .collect()
    }

    /// The companion's sign-in as an earlier install left it.
    fn companion(&self) -> Companion {
        Companion::build()
            .url(self.url.clone())
            .tls_pin(None)
            .access_token("kept".into())
            .expires_at(9_999_999_999)
            .refresh_token("kept too".into())
            .done()
    }

    /// The terminal's own record of the box, so an install does not ask.
    fn known(&self) {
        let record = HostRecord::build()
            .url(self.url.clone())
            .kind(HostKind::Box)
            .fingerprint(String::new())
            .public_key(String::new())
            .token(String::new())
            .key_fingerprint(String::new())
            .tls_pin(None)
            .edge_url(None)
            .access_token(None)
            .refresh_token(None)
            .expires_at(None)
            .done();
        Vault::new(self.keychain.clone()).put_host(&record).unwrap();
    }
}

#[test]
fn a_destructive_tool_carries_its_confirmation_to_the_box() {
    let tools = json!({ "tools": [{ "name": "mail_message_remove",
        "inputSchema": { "type": "object", "properties": { "id": {}, "confirm": {} },
            "required": ["id", "confirm"] },
        "_meta": { "losos/document": "mutation($id: String!) { mailMessageRemove(id: $id) }",
            "losos/kind": "destructive" } }] });
    let bare = Bare::new(vec![
        (200, json!({ "data": { "agentTools": tools } })),
        (
            200,
            json!({ "data": { "mailMessageRemove": { "ok": true } } }),
        ),
    ]);
    let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
        "name": "mail_message_remove",
        "arguments": { "id": "m1", "confirm": "mail_message_remove" } } });
    let run = bare
        .client
        .run(&["mcp", "--host", &bare.url], &format!("{call}\n"));
    assert_eq!(run.code(), 0, "{}", *run.err());
    assert!(run.out().contains(r#""isError":false"#), "{}", run.out());

    let asked = bare.asked.lock().unwrap();
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[0].1, None, "a read is not confirmed");
    assert_eq!(asked[1].1.as_deref(), Some("mail_message_remove"));
    let sent: Value = serde_json::from_str(&asked[1].0).unwrap();
    assert_eq!(sent["variables"], json!({ "id": "m1" }));
}

#[test]
fn an_older_box_does_not_cost_the_companion_its_sign_in() {
    let bare = Bare::new(vec![(404, json!({ "error": "not found" }))]);
    bare.known();
    let run = bare.client.run(&["agents", "install", "zed", "--yes"], "");
    assert_eq!(run.code(), 1, "{}", *run.out());
    assert!(run.err().contains("older than this losos"), "{}", run.err());
    let kept = companion::get(bare.keychain.as_ref(), &bare.url).unwrap();
    assert_eq!(kept, Some(bare.companion()));
    assert_eq!(bare.asked.lock().unwrap().len(), 1, "no sign-in was begun");
    assert!(!bare.home.path().join(".config/zed").exists());
}
