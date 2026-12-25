//! A box or an edge on loopback that answers the envelope the way lososd and
//! losos-registrar do, with losos-access's own server half, and an `Io` that
//! captures what a command prints. A box also plays `LosOS` Login's device
//! sign-in for the companion ([`Login`]) and takes its Bearer tokens.

mod cert;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod fixtures;
pub(crate) mod graph;
mod login;
#[cfg(not(target_arch = "wasm32"))]
mod recorded;
mod serve;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use recorded::Recorded;

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub(crate) use login::Login;
use losos::commands::{run, Io};
use losos::keychain::{Keychain, MemoryKeychain};
use losos_access::HostKey;
use serde_json::Value;
use serve::serve;

/// Where every mock box says it is reached through its edge.
pub(crate) const EDGE_URL: &str = "https://mattbox.losos.example";

pub(crate) const TOKEN: &str = "losos_pat_0123abcd_00112233445566778899aabbccddeeff00112233";

/// What a host does with a call that opened: status and body.
pub(crate) type Handler = dyn Fn(&str, &str, &Value) -> (u16, Value) + Send + Sync;

#[derive(losos_fields::Fields)]
#[fields(get(url, host, calls, login, keyless))]
pub(crate) struct Mock {
    url: String,
    /// The key it serves and seals with; a test may swap it.
    host: Arc<Mutex<HostKey>>,
    /// The seeded keys it accepts; a test may add one.
    ring: Arc<Mutex<String>>,
    /// Every call that opened: method, path, body.
    calls: Arc<Mutex<Vec<(String, String, Value)>>>,
    /// `LosOS` Login's side of the companion's sign-in.
    login: Arc<Mutex<Login>>,
    keyless: Arc<std::sync::atomic::AtomicBool>,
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
#[derive(losos_fields::Fields)]
#[fields(get(der, key_der, spki))]
pub(crate) struct Cert {
    pem: String,
    key: String,
    der: Vec<u8>,
    /// The private key, PKCS#8 DER.
    #[cfg(not(target_arch = "wasm32"))]
    key_der: Vec<u8>,
    /// The key pair's subjectPublicKeyInfo, DER.
    spki: Vec<u8>,
}

/// A shared buffer a command writes into.
#[derive(Clone, Default)]
pub(crate) struct Captured(Arc<Mutex<Vec<u8>>>);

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
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Run {
    code: u8,
    out: String,
    err: String,
}

#[derive(losos_fields::Fields)]
#[fields(edit(env))]
pub(crate) struct Client {
    keychain: Arc<dyn Keychain + Send + Sync>,
    env: HashMap<String, String>,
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
        let mut io = Io::build()
            .out(Box::new(out.clone()))
            .err(Box::new(err.clone()))
            .stdin(Box::new(std::io::Cursor::new(stdin.as_bytes().to_vec())))
            .env(self.env.clone())
            .keychain(self.keychain.clone())
            .stdin_tty(false)
            .stdout_tty(false)
            .stderr_tty(false)
            .done();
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
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Owner {
    key: HostKey,
    file: tempfile::NamedTempFile,
}

pub(crate) fn owner() -> Owner {
    let key = HostKey::generate("Owner <owner@example.org>").unwrap();
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(key.armored_secret().unwrap().as_bytes())
        .unwrap();
    Owner { key, file }
}
