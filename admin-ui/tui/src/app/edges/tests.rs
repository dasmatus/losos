use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::Arc;

use super::*;
use crate::keychain::MemoryKeychain;

/// An edge that answers every call with `status` and `body`, and the calls.
fn edge(status: &'static str, body: &'static str) -> (Edge, std::sync::mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let url = format!("http://{}", listener.local_addr().expect("an address"));
    let (heard, calls) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream);
            let mut lines = Vec::new();
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).expect("a line");
                if line.trim().is_empty() {
                    break;
                }
                lines.push(line.trim().to_string());
            }
            let length = lines.iter().find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("content-length")
                    .then(|| value.trim().parse::<usize>().ok())?
            });
            let mut asked = vec![0; length.unwrap_or(0)];
            reader.read_exact(&mut asked).expect("a body");
            let line = format!("{} {}", lines[0], String::from_utf8_lossy(&asked));
            let _ = heard.send(line);
            let answer = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            reader
                .into_inner()
                .write_all(answer.as_bytes())
                .expect("sent");
        }
    });
    (Edge::new("losos-edge".into(), url), calls)
}

fn client() -> Client {
    Client::new(Arc::new(MemoryKeychain::default()))
}

fn saved() -> Vec<String> {
    [
        "https://mattbox.local",
        "https://box.example.org",
        "https://den.local",
    ]
    .map(String::from)
    .into()
}

#[test]
fn an_edge_stands_for_the_boxes_it_names_and_no_other() {
    let (first, calls) = edge("200 OK", r#"{"names":["mattbox","never-met"]}"#);
    let (none, _) = edge("200 OK", r#"{"names":[]}"#);
    let (older, _) = edge("404 Not Found", "");
    let found = client()
        .serving(&[none, older, first.clone()], &[], &saved())
        .expect("a list");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].url(), first.url());
    assert_eq!(found[0].boxes(), &["mattbox"]);
    // A box saved under a public name is not told to an edge.
    let call = calls.recv().expect("a call");
    assert!(call.starts_with("POST /sign-in/boxes "), "{call}");
    assert!(call.ends_with(r#"{"names":["den","mattbox"]}"#), "{call}");
}

#[test]
fn nothing_is_asked_without_a_box() {
    let (edge, calls) = edge("200 OK", r#"{"names":["mattbox"]}"#);
    assert_eq!(client().serving(&[edge], &[], &[]).expect("a list"), []);
    assert!(calls.try_recv().is_err());
}

#[test]
fn a_name_gets_its_box_from_the_edge() {
    let (one, calls) = edge(
        "200 OK",
        r#"{"name":"mattbox","url":"https://mattbox.local/"}"#,
    );
    let sent = client().sent_by(one.url(), "anna").expect("an answer");
    assert_eq!(sent.as_deref(), Some("mattbox"));
    let call = calls.recv().expect("a call");
    assert!(call.ends_with(r#"{"name":"anna"}"#), "{call}");
    let (empty, _) = edge("503 Service Unavailable", "{}");
    assert_eq!(
        client().sent_by(empty.url(), "anna").expect("an answer"),
        None
    );
}
