//! A tiny in-process mock rqlite HTTP server backed by SQLite.

use super::mock_sql::{execute, query};
use rusqlite::Connection;
use serde_json::json;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub(super) struct Mock {
    pub url: String,
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Mock {
    pub(super) fn start() -> Mock {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.set_nonblocking(true).expect("nonblocking");
        let port = listener.local_addr().expect("addr").port();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let db = Arc::new(Mutex::new(Connection::open_in_memory().expect("db")));
        let handle = std::thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => serve(stream, &db),
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(2));
                    }
                    Err(_) => break,
                }
            }
        });
        Mock {
            url: format!("http://127.0.0.1:{port}"),
            stop,
            handle: Some(handle),
        }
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

fn serve(mut stream: TcpStream, db: &Mutex<Connection>) {
    let Ok((target, body)) = read_request(&mut stream) else {
        return;
    };
    let (path, query_text) = target.split_once('?').unwrap_or((&target, ""));
    let (status, reply) = match path {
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
}

fn read_request(stream: &mut TcpStream) -> anyhow::Result<(String, Vec<u8>)> {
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
        for line in head.split("\r\n") {
            if let Some((name, value)) = line.split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    length = value.trim().parse().unwrap_or(0);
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
        return Ok((target, raw[start..end].to_vec()));
    }
}
