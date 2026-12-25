use super::*;
use losos_forge_core::paths::CommitId;
use serde_json::Value;
use std::sync::Arc;

fn repo() -> Repo {
    Repo::build()
        .id(1)
        .owner_id(1)
        .owner("matus".into())
        .name("site".into())
        .description(String::new())
        .private(true)
        .visibility(crate::forge::db::Visibility::Private)
        .default_branch("main".into())
        .fork_of(None)
        .created(String::new())
        .updated(String::new())
        .chat_room(Some("!room:mattbox.local".into()))
        .done()
}

#[test]
fn pushes_reach_subscribers_and_the_socket() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let s2 = seen.clone();
    subscribe(Box::new(move |e| s2.lock().unwrap().push(e.clone())));

    let dir = tempfile::tempdir().unwrap();
    let sock = dir.path().join("events.sock");
    let listener = std::os::unix::net::UnixListener::bind(&sock).unwrap();
    deliver_to(sock);
    let server = std::thread::spawn(move || {
        let (mut c, _) = listener.accept().unwrap();
        // The head and the body can arrive in separate reads on a busy
        // machine: read until the body is as long as its header says.
        let mut request = Vec::new();
        let mut buf = vec![0u8; 4096];
        loop {
            let n = c.read(&mut buf).unwrap();
            request.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&request);
            let done = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                let length = head
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|v| v.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                body.len() >= length
            });
            if done || n == 0 {
                break;
            }
        }
        c.write_all(b"HTTP/1.1 204 No Content\r\n\r\n").unwrap();
        String::from_utf8_lossy(&request).to_string()
    });

    let a = "a".repeat(40);
    pushed(
        &repo(),
        "matus",
        &[
            ("refs/heads/main".into(), CommitId::none().into(), a.clone()),
            ("refs/heads/old".into(), a.clone(), CommitId::none().into()),
        ],
    );
    let request = server.join().unwrap();
    assert!(request.starts_with("POST /events HTTP/1.1"));
    let body: Value = serde_json::from_str(request.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(body["kind"], "push");
    assert_eq!(body["ref"], "refs/heads/main");
    assert_eq!(body["after"], a);
    assert_eq!(body["private"], true);
    assert_eq!(body["chatRoom"], "!room:mattbox.local");
    // The deletion is not an event.
    let seen = seen.lock().unwrap();
    assert!(seen
        .iter()
        .all(|e| !matches!(e, Event::Push { after, .. } if after == CommitId::none())));
}
