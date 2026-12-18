use super::{Account, Daemon, Engine, Swarm, SwarmJoin};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixListener;
use std::sync::mpsc;

/// A stand-in daemon: answers each request in turn with the next canned
/// `(status, body)` and sends back the request line and body it got.
fn fake(
    answers: Vec<(u16, &'static str)>,
) -> (tempfile::TempDir, Daemon, mpsc::Receiver<(String, String)>) {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("docker.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for (status, body) in answers {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let mut length = 0;
            loop {
                let mut header = String::new();
                reader.read_line(&mut header).unwrap();
                if header == "\r\n" {
                    break;
                }
                if let Some(n) = header.strip_prefix("Content-Length: ") {
                    length = n.trim().parse().unwrap();
                }
            }
            let mut sent = vec![0; length];
            reader.read_exact(&mut sent).unwrap();
            tx.send((line.trim().to_string(), String::from_utf8(sent).unwrap()))
                .unwrap();
            let mut out = stream;
            write!(
                out,
                "HTTP/1.0 {status} X\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
    });
    (dir, Daemon { socket }, rx)
}

#[test]
fn accounts_have_their_own_user_and_socket() {
    assert_eq!(Account::named("shared"), Some(Account::Shared));
    assert_eq!(Account::named("docker-shared"), None);
    assert_eq!(Account::Kindashared.daemon_user(), "docker-kindashared");
    let socket = Account::Notshared.socket();
    assert_eq!(
        socket.to_str(),
        Some("/run/losos-docker/notshared/docker.sock")
    );
}

#[test]
fn version_and_a_lone_engine() {
    let (_dir, daemon, rx) = fake(vec![
        (200, r#"{"Version":"29.8.0"}"#),
        (200, r#"{"Swarm":{"LocalNodeState":"inactive"}}"#),
    ]);
    assert_eq!(daemon.version().unwrap(), "29.8.0");
    assert_eq!(daemon.swarm().unwrap(), Swarm::Alone);
    assert_eq!(rx.recv().unwrap().0, "GET /version HTTP/1.0");
    assert_eq!(rx.recv().unwrap().0, "GET /info HTTP/1.0");
}

#[test]
fn a_manager_hands_out_its_tokens() {
    let info = r#"{"Swarm":{"LocalNodeState":"active","ControlAvailable":true,
        "Cluster":{"ID":"c1"},"RemoteManagers":[{"Addr":"192.168.1.2:2377"}]}}"#;
    let tokens = r#"{"JoinTokens":{"Worker":"SWMTKN-w","Manager":"SWMTKN-m"}}"#;
    let (_dir, daemon, _rx) = fake(vec![(200, info), (200, tokens)]);
    let Swarm::Manager { cluster, join } = daemon.swarm().unwrap() else {
        panic!("not a manager");
    };
    assert_eq!(cluster, "c1");
    assert_eq!(join.managers, ["192.168.1.2:2377"]);
    assert_eq!(join.worker_token, "SWMTKN-w");
    assert_eq!(join.manager_token, "SWMTKN-m");
}

#[test]
fn a_worker_is_told_apart() {
    let info =
        r#"{"Swarm":{"LocalNodeState":"active","ControlAvailable":false,"Cluster":{"ID":"c1"}}}"#;
    let (_dir, daemon, _rx) = fake(vec![(200, info)]);
    assert_eq!(
        daemon.swarm().unwrap(),
        Swarm::Worker {
            cluster: "c1".into()
        }
    );
}

#[test]
fn join_listens_everywhere_and_advertises_the_lan() {
    let (_dir, daemon, rx) = fake(vec![(200, "")]);
    let join = SwarmJoin {
        managers: vec!["192.168.1.2:2377".into()],
        worker_token: "SWMTKN-w".into(),
        manager_token: "SWMTKN-m".into(),
    };
    daemon.swarm_join(&join, "192.168.1.3").unwrap();
    let (line, body) = rx.recv().unwrap();
    assert_eq!(line, "POST /swarm/join HTTP/1.0");
    let sent: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(sent["ListenAddr"], "0.0.0.0:2377");
    assert_eq!(sent["AdvertiseAddr"], "192.168.1.3");
    assert_eq!(sent["JoinToken"], "SWMTKN-w");
    assert_eq!(sent["RemoteAddrs"][0], "192.168.1.2:2377");
}

#[test]
fn a_refusal_carries_the_daemons_message() {
    let (_dir, daemon, _rx) = fake(vec![(
        503,
        r#"{"message":"This node is already part of a swarm."}"#,
    )]);
    let error = daemon.swarm_init("192.168.1.2").unwrap_err().to_string();
    assert!(error.contains("already part of a swarm"), "{error}");
}

#[test]
fn leaving_when_alone_is_no_error() {
    let (_dir, daemon, _rx) = fake(vec![(503, r#"{"message":"not part of a swarm"}"#)]);
    daemon.swarm_leave().unwrap();
}
