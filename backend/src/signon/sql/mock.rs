//! A tiny in-process mock rqlite HTTPS server backed by SQLite, asking
//! for the password as the real one does.

use super::access::RqliteAt;
use super::mock_sql::{execute, query};
use assert_fs::TempDir;
use rusqlite::Connection;
use rustls::pki_types::PrivatePkcs8KeyDer;
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use serde_json::json;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(losos_fields::Fields)]
#[fields(get(access, let_in), edit(access))]
pub(crate) struct Mock {
    access: RqliteAt,
    /// How many requests came with the right password.
    let_in: Arc<AtomicUsize>,
    _files: TempDir,
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Mock {
    pub(crate) fn start() -> Mock {
        let files = TempDir::new().expect("folder");
        let access = RqliteAt::build()
            .url(String::new())
            .password_file(files.path().join("password"))
            .certificate(files.path().join("cert.pem"))
            .done();
        std::fs::write(access.password_file(), "the-password\n").expect("password");
        let expected = access.authorization().expect("authorization");
        let config = Arc::new(Mock::certified(&access));
        let let_in = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&let_in);
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.set_nonblocking(true).expect("nonblocking");
        let port = listener.local_addr().expect("addr").port();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let db = Arc::new(Mutex::new(Connection::open_in_memory().expect("db")));
        let handle = std::thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        let tls = ServerConnection::new(Arc::clone(&config)).expect("tls");
                        serve(StreamOwned::new(tls, stream), &db, &expected, &counted);
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(2));
                    }
                    Err(_) => break,
                }
            }
        });
        Mock {
            access: access.with_url(format!("https://127.0.0.1:{port}")),
            let_in,
            _files: files,
            stop,
            handle: Some(handle),
        }
    }

    /// Write a certificate shaped like modules/login-rqlite.cnf's where
    /// `access` looks for it, and serve with its key.
    pub(super) fn certified(access: &RqliteAt) -> ServerConfig {
        let key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ED25519).expect("key");
        let names = vec!["losos-rqlite".to_owned(), "127.0.0.1".to_owned()];
        let mut params = rcgen::CertificateParams::new(names).expect("names");
        params.is_ca = rcgen::IsCa::ExplicitNoCa;
        let made = params.self_signed(&key).expect("certificate");
        std::fs::write(access.certificate(), made.pem()).expect("cert.pem");
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("versions")
            .with_no_client_auth()
            .with_single_cert(
                vec![made.der().clone()],
                PrivatePkcs8KeyDer::from(key.serialize_der()).into(),
            )
            .expect("server")
    }
}

impl Drop for Mock {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

type Secured = StreamOwned<ServerConnection, std::net::TcpStream>;

/// Answer one request. One with the password is counted before the reply,
/// so whoever has the reply also sees the count.
fn serve(mut stream: Secured, db: &Mutex<Connection>, expected: &str, let_in: &AtomicUsize) {
    let Ok((target, sent, body)) = read_request(&mut stream) else {
        return;
    };
    let known = sent == expected;
    if known {
        let_in.fetch_add(1, Ordering::Relaxed);
    }
    let (path, query_text) = target.split_once('?').unwrap_or((&target, ""));
    let (status, reply) = match path {
        _ if !known => (401, json!({"error": "unauthorized"})),
        "/readyz" => (200, json!({"status": "ok"})),
        "/db/execute" => execute(db, &body, query_text.contains("transaction")),
        "/db/query" => query(db, &body),
        _ => (404, json!({"error": "not found"})),
    };
    let data = serde_json::to_vec(&reply).unwrap_or_default();
    let head = format!(
        "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        data.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(&data);
    stream.conn.send_close_notify();
    let _ = stream.flush();
}

/// The target, the `Authorization` header and the body.
fn read_request(stream: &mut Secured) -> anyhow::Result<(String, String, Vec<u8>)> {
    let mut raw = Vec::new();
    let mut buf = [0_u8; 1024];
    loop {
        let read = stream.read(&mut buf)?;
        if read == 0 {
            anyhow::bail!("closed");
        }
        raw.extend_from_slice(&buf[..read]);
        let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") else {
            continue;
        };
        let head = String::from_utf8_lossy(&raw[..pos]).to_string();
        let mut length = 0;
        let mut sent = String::new();
        for line in head.split("\r\n") {
            if let Some((name, value)) = line.split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    length = value.trim().parse().unwrap_or(0);
                } else if name.eq_ignore_ascii_case("authorization") {
                    value.trim().clone_into(&mut sent);
                }
            }
        }
        let start = pos + 4;
        while raw.len() < start + length {
            let read = stream.read(&mut buf)?;
            if read == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..read]);
        }
        let target = head
            .split("\r\n")
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .unwrap_or("")
            .to_owned();
        let end = (start + length).min(raw.len());
        return Ok((target, sent, raw[start..end].to_vec()));
    }
}
