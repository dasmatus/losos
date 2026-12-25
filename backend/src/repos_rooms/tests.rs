use super::*;

#[test]
fn rooms_are_remembered_per_repository() {
    let dir = tempfile::tempdir().unwrap();
    let rooms = Rooms::at(dir.path().join("git-rooms.json"));
    assert_eq!(rooms.get("notshared", "site"), None);
    rooms.set("notshared", "site", "!a:mattbox.local").unwrap();
    rooms.set("jana", "notes", "!b:mattbox.local").unwrap();
    assert_eq!(
        rooms.get("notshared", "site").as_deref(),
        Some("!a:mattbox.local")
    );
    assert_eq!(rooms.get("notshared", "notes"), None);
}

#[test]
fn the_socket_takes_one_event_per_connection() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("events.sock");
    let (tx, rx) = std::sync::mpsc::channel();
    listen(&path, move |v| {
        let _ = tx.send(v);
    })
    .unwrap();
    let body = r#"{"kind":"push"}"#;
    let mut s = std::os::unix::net::UnixStream::connect(&path).unwrap();
    write!(
        s,
        "POST /events HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    let mut answer = String::new();
    s.read_to_string(&mut answer).unwrap();
    assert!(answer.starts_with("HTTP/1.1 204"), "{answer}");
    let got = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(got["kind"], "push");

    let mut s = std::os::unix::net::UnixStream::connect(&path).unwrap();
    write!(s, "POST /events HTTP/1.1\r\nContent-Length: 999999\r\n\r\n").unwrap();
    let mut answer = String::new();
    s.read_to_string(&mut answer).unwrap();
    assert!(answer.starts_with("HTTP/1.1 413"), "{answer}");
}
