//! A stand-in LosOS Login that knows two tokens of Ada's, only at the
//! address they were issued at.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};

use serde_json::{json, Value};

/// Whose token it is.
#[derive(Clone, Copy)]
pub(crate) enum Client {
    /// Ada's AI tools.
    Companion,
    /// Ada's computer's backups.
    Backups,
}

impl Client {
    /// The header's value that carries its token.
    pub(crate) fn bearer(self) -> &'static str {
        match self {
            Client::Companion => "Bearer losos_at_ada.companion",
            Client::Backups => "Bearer losos_at_ada.backups",
        }
    }

    fn id(self) -> &'static str {
        match self {
            Client::Companion => "losos-companion",
            Client::Backups => "losos-backups",
        }
    }
}

/// Starts it and says where it listens.
pub(crate) fn start() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            answer(stream);
        }
    });
    address
}

fn answer(mut stream: TcpStream) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let (mut head, mut length) = (String::new(), 0);
    while !head.ends_with("\r\n\r\n") {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap() == 0 {
            return;
        }
        if let Some(told) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = told.trim().parse().unwrap();
        }
        head.push_str(&line);
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let body = String::from_utf8(body).unwrap();
    let here = head.contains("X-Forwarded-Host: mattbox.local\r\n");
    let verdict = verdict(&body)
        .filter(|_| here)
        .unwrap_or(json!({ "active": false }))
        .to_string();
    let length = verdict.len();
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {length}\r\n\r\n{verdict}"
    );
}

fn verdict(asked: &str) -> Option<Value> {
    let client = [Client::Companion, Client::Backups]
        .into_iter()
        .find(|client| asked.contains(client.bearer().trim_start_matches("Bearer ")))?;
    Some(json!({
        "active": true, "client_id": client.id(), "exp": 4_000_000_000_u64, "username": "ada",
    }))
}
