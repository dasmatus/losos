//! A box or an edge on loopback that answers the envelope the way lososd and
//! losos-registrar do, with losos-access's own server half, and an `Io` that
//! captures what a command prints. A box also plays `LosOS` Login's device
//! sign-in for the companion ([`Login`]) and takes its Bearer tokens on the
//! companion's routes, as lososd does.

#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod fixtures;
#[cfg(not(target_arch = "wasm32"))]
mod recorded;
mod serve;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use recorded::Recorded;

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use losos::commands::{run, Io};
use losos::keychain::{Keychain, MemoryKeychain};
use losos_access::HostKey;
use serde_json::{json, Value};
use serve::serve;

/// Where every mock box says it is reached through its edge.
pub(crate) const EDGE_URL: &str = "https://mattbox.losos.example";

pub(crate) const TOKEN: &str = "losos_pat_0123abcd_00112233445566778899aabbccddeeff00112233";

/// What a host does with a call that opened: status and body.
pub(crate) type Handler = dyn Fn(&str, &str, &Value) -> (u16, Value) + Send + Sync;

pub(crate) struct Mock {
    pub url: String,
    /// The key it serves and seals with; a test may swap it.
    pub host: Arc<Mutex<HostKey>>,
    /// The seeded keys it accepts; a test may add one.
    pub ring: Arc<Mutex<String>>,
    /// Every call that opened: method, path, body.
    pub calls: Arc<Mutex<Vec<(String, String, Value)>>>,
    /// `LosOS` Login's side of the companion's sign-in.
    pub login: Arc<Mutex<Login>>,
    pub keyless: Arc<std::sync::atomic::AtomicBool>,
}

/// What the box's `LosOS` Login knows of the companion.
#[derive(Default)]
pub(crate) struct Login {
    /// The browser says no instead of approving.
    pub deny: bool,
    /// How often the companion's token endpoint was asked for the device code.
    pub polls: u32,
    /// The same, for the terminal's own client.
    tui_polls: u32,
    /// Live access tokens.
    pub access: Vec<String>,
    /// Which client each access token was issued to.
    clients: HashMap<String, String>,
    /// The one refresh token that still counts.
    pub refresh: Option<String>,
    pub refreshes: u32,
    /// Tokens handed back at the revocation endpoint.
    pub revoked: Vec<String>,
    /// Every Bearer token the box was shown, live or not.
    pub shown: Vec<String>,
    issued: u32,
}

impl Login {
    fn issue(&mut self, client: &str) -> Value {
        self.issued += 1;
        let access = format!("authelia_at_{}.sig", self.issued);
        let refresh = format!("authelia_rt_{}.sig", self.issued);
        self.access.push(access.clone());
        self.clients.insert(access.clone(), client.to_string());
        self.refresh = Some(refresh.clone());
        json!({ "access_token": access, "refresh_token": refresh,
            "expires_in": 3599, "token_type": "bearer", "scope": "openid profile offline_access" })
    }

    /// The box stops taking every access token it handed out, as an hour
    /// going by does.
    pub(crate) fn expire(&mut self) {
        self.access.clear();
    }

    /// The token endpoint, the device authorization and the revocation.
    fn answer(&mut self, url: &str, path: &str, form: &HashMap<String, String>) -> (u16, Value) {
        let oauth = |error: &str| (400, json!({ "error": error }));
        let client = form.get("client_id").map(String::as_str);
        if !matches!(
            client,
            Some(losos_access::COMPANION_CLIENT_ID | losos_access::TUI_CLIENT_ID)
        ) {
            return (401, json!({ "error": "invalid_client" }));
        }
        let client = client.unwrap_or("");
        match path {
            "/auth/api/oidc/device-authorization" => {
                let page = format!("{url}/auth/consent/openid/device-authorization");
                (
                    200,
                    json!({ "device_code": "authelia_dc_1", "user_code": "WDJBMJHT",
                    "verification_uri": page,
                    "verification_uri_complete": format!("{page}?user_code=WDJBMJHT"),
                    "expires_in": 600, "interval": 0 }),
                )
            }
            "/auth/api/oidc/token" => match form.get("grant_type").map(String::as_str) {
                Some("urn:ietf:params:oauth:grant-type:device_code") => {
                    let count = if client == losos_access::TUI_CLIENT_ID {
                        self.tui_polls += 1;
                        self.tui_polls
                    } else {
                        self.polls += 1;
                        self.polls
                    };
                    if form.get("device_code").map(String::as_str) != Some("authelia_dc_1") {
                        oauth("invalid_grant")
                    } else if count == 1 {
                        oauth("authorization_pending")
                    } else if self.deny {
                        oauth("access_denied")
                    } else {
                        (200, self.issue(client))
                    }
                }
                Some("refresh_token") => {
                    // A refresh token counts once; showing an old one ends
                    // the whole sign-in, as LosOS Login does.
                    if form.get("refresh_token") == self.refresh.as_ref() {
                        self.refreshes += 1;
                        // The access token it replaces stops counting too.
                        self.access.clear();
                        (200, self.issue(client))
                    } else {
                        self.access.clear();
                        self.refresh = None;
                        oauth("invalid_grant")
                    }
                }
                _ => oauth("unsupported_grant_type"),
            },
            "/auth/api/oidc/revocation" => {
                let token = form.get("token").cloned().unwrap_or_default();
                self.access.retain(|t| *t != token);
                if self.refresh.as_ref() == Some(&token) {
                    self.refresh = None;
                }
                self.revoked.push(token);
                (200, json!({}))
            }
            _ => (404, json!({ "error": "not here" })),
        }
    }
}

impl Mock {
    pub(crate) fn fingerprint(&self) -> String {
        self.host.lock().unwrap().fingerprint().to_string()
    }

    pub(crate) fn seed(&self, armored_public: &str) {
        let mut ring = self.ring.lock().unwrap();
        ring.push('\n');
        ring.push_str(armored_public);
    }
}

/// A box (`edge` false) or an edge, accepting `seeded` keys and `TOKEN`.
pub(crate) fn mock(edge: bool, seeded: &str, handler: Box<Handler>) -> Mock {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    serve(server, "http", edge, seeded, handler)
}

/// The same over HTTPS with `cert`, as a box serves its own self-signed
/// certificate.
pub(crate) fn mock_tls(edge: bool, seeded: &str, handler: Box<Handler>, cert: &Cert) -> Mock {
    let server = tiny_http::Server::https("127.0.0.1:0", cert.config()).unwrap();
    serve(server, "https", edge, seeded, handler)
}

/// A self-signed certificate for 127.0.0.1.
pub(crate) struct Cert {
    pub pem: String,
    pub key: String,
    pub der: Vec<u8>,
    /// The private key, PKCS#8 DER.
    #[cfg(not(target_arch = "wasm32"))]
    pub key_der: Vec<u8>,
    /// The key pair's subjectPublicKeyInfo, DER.
    pub spki: Vec<u8>,
}

impl Cert {
    pub(crate) fn new() -> Cert {
        let made = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into(), "localhost".into()])
            .unwrap();
        Cert {
            pem: made.cert.pem(),
            key: made.signing_key.serialize_pem(),
            der: made.cert.der().to_vec(),
            #[cfg(not(target_arch = "wasm32"))]
            key_der: made.signing_key.serialize_der(),
            spki: rcgen::PublicKeyData::subject_public_key_info(&made.signing_key),
        }
    }

    pub(crate) fn config(&self) -> tiny_http::SslConfig {
        tiny_http::SslConfig {
            certificate: self.pem.clone().into_bytes(),
            private_key: self.key.clone().into_bytes(),
        }
    }

    /// What the client pins: the SHA-256 of the DER, hex.
    pub(crate) fn pin(&self) -> String {
        use sha2::Digest;
        hex::encode(sha2::Sha256::digest(&self.der))
    }
}

/// A shared buffer a command writes into.
#[derive(Clone, Default)]
pub(crate) struct Captured(pub Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Captured {
    pub(crate) fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}

/// One run of the client, as a script would make it: no terminal.
pub(crate) struct Run {
    pub code: u8,
    pub out: String,
    pub err: String,
}

pub(crate) struct Client {
    pub keychain: Arc<dyn Keychain + Send + Sync>,
    pub env: HashMap<String, String>,
}

pub(crate) fn fake_bin(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fake-bin")
        .join(name)
        .display()
        .to_string()
}

impl Client {
    pub(crate) fn new() -> Client {
        Client::with(Arc::new(MemoryKeychain::new()))
    }

    pub(crate) fn with(keychain: Arc<dyn Keychain + Send + Sync>) -> Client {
        let mut env = HashMap::new();
        env.insert("PATH".into(), std::env::var("PATH").unwrap_or_default());
        env.insert("LANG".into(), "en_US.UTF-8".into());
        Client { keychain, env }
    }

    pub(crate) fn set(&mut self, name: &str, value: &str) -> &mut Client {
        self.env.insert(name.into(), value.into());
        self
    }

    pub(crate) fn run(&self, args: &[&str], stdin: &str) -> Run {
        let out = Captured::default();
        let err = Captured::default();
        let mut io = Io {
            out: Box::new(out.clone()),
            err: Box::new(err.clone()),
            stdin: Box::new(std::io::Cursor::new(stdin.as_bytes().to_vec())),
            env: self.env.clone(),
            keychain: self.keychain.clone(),
            stdin_tty: false,
            stdout_tty: false,
            stderr_tty: false,
        };
        let command_line: Vec<String> = std::iter::once("losos")
            .chain(args.iter().copied())
            .map(str::to_string)
            .collect();
        let code = run(&command_line, &mut io);
        Run {
            code,
            out: out.text(),
            err: err.text(),
        }
    }
}

/// The owner's key, as `gpg --export-secret-keys --armor` would give it.
pub(crate) struct Owner {
    pub key: HostKey,
    pub file: tempfile::NamedTempFile,
}

pub(crate) fn owner() -> Owner {
    let key = HostKey::generate("Owner <owner@example.org>").unwrap();
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(key.armored_secret().unwrap().as_bytes())
        .unwrap();
    Owner { key, file }
}
