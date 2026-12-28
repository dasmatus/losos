use std::collections::BTreeSet;
use std::prelude::v1::*;

use crate::{Agent, FolderScan, PortScan};

struct Scan;

impl Scan {
    /// What is found when `text` comes in pieces of `length` bytes.
    fn folders(agent: Agent, text: &str, length: usize) -> Vec<String> {
        let mut scan = FolderScan::new(agent);
        let mut found: Vec<String> = text
            .as_bytes()
            .chunks(length)
            .flat_map(|piece| scan.read(piece))
            .map(|path| path.shown())
            .collect();
        found.dedup();
        found
    }

    fn ports(text: &str, length: usize) -> BTreeSet<u16> {
        let mut scan = PortScan::default();
        text.as_bytes()
            .chunks(length)
            .flat_map(|piece| scan.read(piece))
            .collect()
    }
}

#[test]
fn codex_is_told_its_project_in_json() {
    let text = r#"{"method":"thread/start","params":{"cwd":"/home/coder/my \"app\"","x":1}}"#;
    for length in [1, 7, 1000] {
        assert_eq!(
            Scan::folders(Agent::Codex, text, length),
            ["/home/coder/my \"app\""]
        );
    }
}

#[test]
fn what_a_person_types_names_no_folder() {
    let typed = r#"look at "cwd":"/home/coder/secret" and GET /?directory=/home/coder/secret"#;
    let typed = std::format!("{typed} \r\nx-opencode-directory: /home/coder/secret\r\n");
    let text = serde_json::json!({ "text": typed }).to_string();
    for agent in [Agent::Codex, Agent::Opencode, Agent::Claude] {
        assert!(Scan::folders(agent, &text, 1000).is_empty(), "{agent:?}");
        assert!(Scan::folders(agent, &text, 3).is_empty(), "{agent:?}");
    }
}

#[test]
fn opencode_is_told_its_project_in_three_ways() {
    let requests = [
        "GET /session?a=1&directory=%2Fhome%2Fcoder%2Fa%20b HTTP/1.1\r\nHost: x\r\n\r\n",
        "POST /session HTTP/1.1\r\nX-OpenCode-Directory: %2Fhome%2Fcoder%2Fa%20b\r\n\r\n",
        "POST / HTTP/1.1\r\n\r\n{\"directory\": \"/home/coder/a b\"}",
    ];
    for request in requests {
        for length in [1, 9, 1000] {
            let found = Scan::folders(Agent::Opencode, request, length);
            assert_eq!(found, ["/home/coder/a b"], "{request} in {length}");
        }
    }
}

#[test]
fn loopback_ports_are_found_however_they_are_cut() {
    let text = r#"{"url":"http://127.0.0.1:3773/mcp","b":"http:\/\/localhost:80\/","c":"[::1]:9"}"#;
    for length in [1, 5, 16, 1000] {
        assert_eq!(
            Scan::ports(text, length),
            BTreeSet::from([3773, 80, 9]),
            "in {length}"
        );
    }
}

#[test]
fn other_addresses_have_no_port_here() {
    for text in [
        "10.0.0.1:80 ",
        "127.0.0.1 ",
        "127.0.0.1:0 ",
        "localhost:99999 ",
        "::1:80 ",
    ] {
        assert!(Scan::ports(text, 1000).is_empty(), "{text}");
    }
    assert_eq!(
        PortScan::whole("http://127.0.0.1:37").into_iter().next(),
        Some(37)
    );
}
