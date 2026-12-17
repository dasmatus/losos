//! The mock host's HTTP side: `LosOS` Login's device flow, the companion's
//! Bearer calls, the host key and the sealed envelope, on one listener.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use losos_access::{open, seal, HostKey, Keyring, Replay};
use serde_json::{json, Value};

use super::{Handler, Login, Mock, EDGE_URL, TOKEN};

/// One answer: status, content type, body.
type Answer = (u16, &'static str, String);

/// Everything the listener's thread answers from.
struct Door {
    url: String,
    edge: bool,
    host: Arc<Mutex<HostKey>>,
    ring: Arc<Mutex<String>>,
    calls: Arc<Mutex<Vec<(String, String, Value)>>>,
    login: Arc<Mutex<Login>>,
    keyless: Arc<AtomicBool>,
    handler: Box<Handler>,
    replay: Replay,
}

pub(super) fn serve(
    server: tiny_http::Server,
    scheme: &str,
    edge: bool,
    seeded: &str,
    handler: Box<Handler>,
) -> Mock {
    let url = format!("{scheme}://{}", server.server_addr().to_ip().unwrap());
    let host = Arc::new(Mutex::new(
        HostKey::generate(if edge {
            "LosOS edge <edge>"
        } else {
            "LosOS box <box>"
        })
        .unwrap(),
    ));
    let mock = Mock {
        url: url.clone(),
        host: host.clone(),
        ring: Arc::new(Mutex::new(seeded.to_string())),
        calls: Arc::new(Mutex::new(Vec::new())),
        login: Arc::new(Mutex::new(Login::default())),
        keyless: Arc::new(AtomicBool::new(false)),
    };
    let door = Door {
        url,
        edge,
        host,
        ring: mock.ring.clone(),
        calls: mock.calls.clone(),
        login: mock.login.clone(),
        keyless: mock.keyless.clone(),
        handler,
        replay: Replay::default(),
    };
    std::thread::spawn(move || {
        for request in server.incoming_requests() {
            door.respond(request);
        }
    });
    mock
}

impl Door {
    fn respond(&self, mut request: tiny_http::Request) {
        let path = request.url().to_string();
        let mut body = Vec::new();
        let _ = request.as_reader().read_to_end(&mut body);
        // What a box's front door answers outside the API: LosOS
        // Cloud's WebDAV asks for credentials, LosOS Repos a page.
        if !self.edge && path.starts_with("/remote.php/") {
            let challenge = tiny_http::Header::from_bytes(
                "WWW-Authenticate",
                r#"Basic realm="LosOS Cloud", charset="UTF-8""#,
            )
            .unwrap();
            let _ = request.respond(
                tiny_http::Response::from_string("")
                    .with_status_code(401)
                    .with_header(challenge),
            );
            return;
        }
        let bearer = request
            .headers()
            .iter()
            .find(|h| h.field.equiv("Authorization"))
            .and_then(|h| h.value.as_str().strip_prefix("Bearer ").map(str::to_string));
        let method = request.method().as_str().to_string();
        let (key_path, call_path) = if self.edge {
            ("/operator/host-key", "/operator/call")
        } else {
            ("/api/access/host-key", "/api/access/call")
        };
        let (status, content_type, text) = if !self.edge && path.starts_with("/auth/api/oidc/") {
            let form: HashMap<String, String> =
                url::form_urlencoded::parse(&body).into_owned().collect();
            let (status, answer) = self.login.lock().unwrap().answer(&self.url, &path, &form);
            (status, "application/json", answer.to_string())
        } else if let Some(token) = bearer.filter(|_| !self.edge) {
            self.companion(&token, &method, &path, &body)
        } else if path == key_path {
            self.host_key()
        } else if path == call_path {
            self.call(&body)
        } else {
            Self::json(404, &json!({ "error": "not here" }))
        };
        let header = tiny_http::Header::from_bytes("Content-Type", content_type).unwrap();
        let _ = request.respond(
            tiny_http::Response::from_string(text)
                .with_status_code(status)
                .with_header(header),
        );
    }

    fn json(status: u16, body: &Value) -> Answer {
        (status, "application/json", body.to_string())
    }

    /// lososd: a live companion token, on the companion's routes only.
    fn companion(&self, token: &str, method: &str, path: &str, body: &[u8]) -> Answer {
        let mut login = self.login.lock().unwrap();
        login.shown.push(token.to_string());
        let client = login.clients.get(token).cloned();
        if !login.access.iter().any(|a| a == token) {
            return Self::json(401, &json!({ "error": "sign in" }));
        }
        if client.as_deref() == Some(losos_access::COMPANION_CLIENT_ID)
            && !losos_access::companion_route(method, path)
        {
            return Self::json(
                403,
                &json!({ "error": "the LosOS companion reads files, repositories, mail and the box's health, nothing else" }),
            );
        }
        let parsed = serde_json::from_slice(body).unwrap_or(Value::Null);
        self.calls
            .lock()
            .unwrap()
            .push((method.to_string(), path.to_string(), parsed.clone()));
        let (status, answer) = (self.handler)(method, path, &parsed);
        Self::json(status, &answer)
    }

    fn host_key(&self) -> Answer {
        if !self.edge && self.keyless.load(Ordering::SeqCst) {
            return Self::json(404, &json!({ "error": "not here" }));
        }
        let host = self.host.lock().unwrap();
        let mut doc =
            json!({ "fingerprint": host.fingerprint(), "publicKey": host.armored_public() });
        // A box behind an edge names it (losos.access.throughEdge).
        if !self.edge {
            doc["edgeUrl"] = json!(EDGE_URL);
        }
        Self::json(200, &doc)
    }

    fn call(&self, body: &[u8]) -> Answer {
        let host = self.host.lock().unwrap();
        let ring = Keyring::parse(&self.ring.lock().unwrap()).unwrap();
        match open(&host, &ring, body, &self.replay, losos_access::now_secs()) {
            Err(refusal) => Self::json(refusal.status(), &json!({ "error": refusal.to_string() })),
            Ok(opened) if opened.request.token != TOKEN => {
                Self::json(403, &json!({ "error": "the token is not known" }))
            }
            Ok(opened) => {
                let r = &opened.request;
                self.calls
                    .lock()
                    .unwrap()
                    .push((r.method.clone(), r.path.clone(), r.body.clone()));
                let (status, answer) = (self.handler)(&r.method, &r.path, &r.body);
                let sealed = seal(&host, &opened.signer, &r.nonce, status, answer).unwrap();
                (200, "application/pgp-encrypted", sealed)
            }
        }
    }
}
