//! The loopback call against stand-in servers: how long it waits, and which
//! answers it takes.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

use super::{Hop, RawAnswer, RawCall};

/// Answers one connection with `raw` and closes it, or holds it open and
/// says nothing. The port it listens on.
fn server(raw: Option<Vec<u8>>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut asked = [0; 4096];
        let _ = stream.read(&mut asked);
        match raw {
            Some(raw) => drop(stream.write_all(&raw)),
            None => std::thread::sleep(Duration::from_secs(5)),
        }
    });
    port
}

async fn ask(raw: Option<Vec<u8>>, patience: Duration) -> std::io::Result<RawAnswer> {
    let hop = Hop::build()
        .port(server(raw))
        .admin_token(None)
        .remote("127.0.0.1")
        .person(None)
        .passed(&[])
        .terminal(false)
        .done();
    let call = RawCall::build()
        .method("GET")
        .path("/api/me")
        .content_type(None)
        .payload(&[])
        .done();
    hop.send_within(&call, patience).await
}

#[tokio::test]
async fn a_call_is_given_up_when_its_patience_ends() {
    let started = Instant::now();
    let given_up = ask(None, Duration::from_millis(200)).await.err().unwrap();
    assert_eq!(given_up.kind(), std::io::ErrorKind::TimedOut);
    assert!(started.elapsed() < Duration::from_secs(4));
}

#[tokio::test]
async fn an_answer_is_whole_or_an_error() {
    let patience = Duration::from_secs(20);
    let told = |length: usize, sent: usize| {
        let mut raw = format!("HTTP/1.1 200 OK\r\ncontent-length: {length}\r\n\r\n").into_bytes();
        raw.resize(raw.len() + sent, b'x');
        Some(raw)
    };
    let most = 8 << 20;
    let whole = ask(told(most, most), patience).await.unwrap();
    assert_eq!((whole.status(), whole.body().len()), (200, most));
    for (length, sent) in [(most + 1, most + 1), (most * 2, most * 2), (10, 9)] {
        let cut = ask(told(length, sent), patience).await.err().unwrap();
        assert_eq!(cut.kind(), std::io::ErrorKind::InvalidData, "{length}");
    }
}
