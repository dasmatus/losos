use super::mesh::Mesh;
use super::{Account, Daemon, Engine, Swarm, SwarmJoin, SwarmNode};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixListener;
use std::sync::mpsc;
mod offer_tests;
mod overlay_tests;
mod prune_tests;
mod swarm_init_tests;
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
    let socket = socket.to_str();
    assert_eq!(socket, Some("/run/losos-docker/notshared/docker.sock"));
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

#[test]
fn nodes_come_from_the_nodes_endpoint() {
    let body = r#"[{"ID":"n1","Description":{"Hostname":"kitchen"},"Spec":{"Role":"manager","Availability":"active"},"Status":{"State":"ready","Addr":"192.168.1.2"},"ManagerStatus":{"Leader":true}}]"#;
    let (_dir, daemon, rx) = fake(vec![(200, body)]);
    assert_eq!(
        daemon.swarm_nodes().unwrap(),
        [SwarmNode {
            id: "n1".into(),
            hostname: "kitchen".into(),
            role: "manager".into(),
            status: "ready".into(),
            availability: "active".into(),
            addr: "192.168.1.2".into(),
        }]
    );
    assert_eq!(rx.recv().unwrap().0, "GET /nodes HTTP/1.0");
}

#[test]
fn a_join_token_posts_managers_token_and_addr() {
    let (_dir, daemon, rx) = fake(vec![(200, "")]);
    daemon
        .swarm_join_token(&["192.168.1.2:2377".into()], "SWMTKN-m", "192.168.1.3")
        .unwrap();
    let (line, body) = rx.recv().unwrap();
    assert_eq!(line, "POST /swarm/join HTTP/1.0");
    let sent: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(sent["RemoteAddrs"][0], "192.168.1.2:2377");
    assert_eq!(sent["JoinToken"], "SWMTKN-m");
    assert_eq!(sent["AdvertiseAddr"], "192.168.1.3");
}

#[test]
fn status_hides_tokens_unless_asked_and_survives_no_socket() {
    let info = r#"{"Swarm":{"LocalNodeState":"active","ControlAvailable":true,"Cluster":{"ID":"c1"},"RemoteManagers":[{"Addr":"192.168.1.2:2377"}]}}"#;
    let tokens = r#"{"JoinTokens":{"Worker":"SWMTKN-w","Manager":"SWMTKN-m"}}"#;
    let nodes = r#"[{"ID":"n1","Description":{"Hostname":"kitchen"},"Spec":{"Role":"manager","Availability":"active"},"Status":{"State":"ready","Addr":"192.168.1.2"},"ManagerStatus":{"Leader":true}}]"#;
    let (_dir, daemon, _rx) = fake(vec![(200, info), (200, tokens), (200, nodes)]);
    let hidden = Mesh::status_of(&daemon, false);
    assert!(hidden.available && hidden.state == "manager");
    assert_eq!(hidden.cluster.as_deref(), Some("c1"));
    assert_eq!(hidden.managers, ["192.168.1.2:2377"]);
    assert_eq!(hidden.nodes.len(), 1);
    assert_eq!(hidden.worker_token, None);
    let (_dir, daemon, _rx) = fake(vec![(200, info), (200, tokens), (200, nodes)]);
    assert_eq!(
        Mesh::status_of(&daemon, true).manager_token.as_deref(),
        Some("SWMTKN-m")
    );
    let gone = Daemon {
        socket: tempfile::tempdir().unwrap().path().join("gone.sock"),
    };
    let down = Mesh::status_of(&gone, true);
    assert!(!down.available && down.state == "unavailable");
}

#[test]
fn a_join_needs_a_host_port_manager_and_a_token() {
    let joined = Mesh::validate_join(" 192.168.1.2:2377 ", " tok ").unwrap();
    assert_eq!(joined, ("192.168.1.2:2377".to_string(), "tok".to_string()));
    for bad in ["", "192.168.1.2", "host:port", ":2377"] {
        assert!(Mesh::validate_join(bad, "tok").is_err(), "{bad}");
    }
    assert!(Mesh::validate_join("192.168.1.2:2377", "  ").is_err());
}
