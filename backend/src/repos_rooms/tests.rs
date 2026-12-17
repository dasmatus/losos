use super::*;
use serde_json::json;

fn who(login: &str) -> String {
    address(login, "mattbox.local", "notshared", "@matus:mattbox.local")
}

#[test]
fn logins_become_chat_addresses() {
    assert_eq!(who("eva@kitchenbox.local"), "@eva:kitchenbox.local");
    assert_eq!(who("notshared"), "@matus:mattbox.local");
    assert_eq!(who("jana"), "@jana:mattbox.local");
}

#[test]
fn each_kind_of_event_reads_as_one_line_with_a_link() {
    let base = "https://mattbox.local";
    let pr = json!({
        "kind": "pull_request", "action": "opened", "owner": "notshared", "repo": "site",
        "number": 3, "title": "Hours <b>", "author": "eva@kitchenbox.local",
        "actor": "eva@kitchenbox.local", "chatRoom": "!r:mattbox.local",
    });
    let n = notice(&pr, base, &who).expect("a notice");
    assert_eq!(
            n.text,
            "@eva:kitchenbox.local opened pull request #3: Hours <b>\nhttps://mattbox.local/repos/notshared/site/pulls/3"
        );
    assert!(n.html.contains("Hours &lt;b&gt;"), "{}", n.html);
    assert!(n.html.contains("https://matrix.to/#/@eva:kitchenbox.local"));

    let push = json!({
        "kind": "push", "owner": "notshared", "repo": "site", "ref": "refs/heads/main",
        "before": "0", "after": "abcdef0123456789", "pusher": "notshared",
    });
    assert_eq!(
            notice(&push, base, &who).unwrap().text,
            "@matus:mattbox.local pushed to main: abcdef0\nhttps://mattbox.local/repos/notshared/site/commits"
        );

    let issue = json!({
        "kind": "issue", "action": "commented", "owner": "notshared", "repo": "site",
        "number": 7, "key": "LOS-7", "title": "Menu", "author": "eva@kitchenbox.local",
    });
    assert!(notice(&issue, base, &who)
        .unwrap()
        .text
        .starts_with("@eva:kitchenbox.local commented on issue LOS-7: Menu"));

    let status = json!({
        "kind": "status", "owner": "notshared", "repo": "site", "sha": "1234567890",
        "context": "build", "state": "failure", "description": "2 tests failed",
    });
    assert!(notice(&status, base, &who)
        .unwrap()
        .text
        .starts_with("build failed on 1234567: 2 tests failed"));
}

#[test]
fn what_nobody_reads_in_a_room_is_left_out() {
    let base = "https://mattbox.local";
    for event in [
        json!({ "kind": "status", "owner": "o", "repo": "r", "state": "pending" }),
        json!({ "kind": "pull_request", "owner": "o", "repo": "r", "number": 1, "action": "labeled" }),
        json!({ "kind": "push", "owner": "o", "repo": "r", "ref": "refs/notes/x" }),
        json!({ "kind": "push", "owner": "../o", "repo": "r", "ref": "refs/heads/x" }),
        json!({ "kind": "other", "owner": "o", "repo": "r" }),
    ] {
        assert_eq!(notice(&event, base, &who), None, "{event}");
    }
}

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
