//! A request to a stdio MCP server ends on time, whatever the server does.

use super::*;
use serde_json::json;
use std::os::unix::fs::PermissionsExt;

struct Server {
    _dir: tempfile::TempDir,
}

impl Server {
    /// A server that is this shell script.
    fn running(script: &str) -> (Self, StdioSession) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server");
        std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        let entry = McpEntry::build()
            .slug("fake".into())
            .display("Fake".into())
            .transport(Transport::Stdio {
                command: path.to_string_lossy().into_owned(),
                args: Vec::new(),
            })
            .enabled(true)
            .owner("eva".into())
            .granted(Vec::new())
            .done();
        let session = StdioSession::open(&entry).unwrap();
        (Server { _dir: dir }, session)
    }

    /// How long a call of one second takes to give up.
    fn gives_up_after(script: &str, call: &Value) -> Duration {
        let (_server, session) = Self::running(script);
        let started = Instant::now();
        let answer = session.request_within(call, Duration::from_secs(1));
        assert_eq!(answer, Err("the MCP did not answer".into()));
        started.elapsed()
    }
}

#[test]
fn notifications_do_not_make_a_request_wait_longer() {
    let chatter = r#"while :; do echo '{"method":"notifications/progress"}'; sleep 0.2; done"#;
    let took = Server::gives_up_after(chatter, &json!({ "id": 2, "method": "tools/list" }));
    assert!(took < Duration::from_secs(4), "{took:?}");
}

#[test]
fn a_server_that_reads_nothing_does_not_hold_the_request() {
    // More than a pipe holds, so a write in this thread would block.
    let call = json!({ "id": 2, "params": "x".repeat(512 * 1024) });
    let took = Server::gives_up_after("sleep 20", &call);
    assert!(took < Duration::from_secs(4), "{took:?}");
}

#[test]
fn an_answer_after_chatter_is_taken() {
    let script = r#"read -r call; echo '{"method":"x"}'; echo '{"id":2,"result":{"ok":true}}'"#;
    let (_server, session) = Server::running(script);
    let answer = session.request(&json!({ "id": 2 })).unwrap();
    assert_eq!(answer, json!({ "ok": true }));
}
