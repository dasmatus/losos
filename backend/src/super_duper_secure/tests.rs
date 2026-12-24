//! The bridge over a real users file, and the socket's own refusals.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use super::*;

/// A simplex-chat with one user and no contacts, and what it was asked.
#[derive(Clone, Default)]
struct Mock(Arc<Mutex<Vec<String>>>);

impl Mock {
    fn recorded(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

impl Transport for Mock {
    fn call(&self, cmd: &str) -> Result<Value, Error> {
        self.0.lock().unwrap().push(cmd.to_string());
        Ok(if cmd.starts_with("/_contacts") {
            json!({ "type": "contactsList", "contacts": [] })
        } else {
            json!({ "type": "activeUser", "user": { "userId": 4 } })
        })
    }
}

fn bridge() -> (tempfile::TempDir, PathBuf, Mock, Bridge<Mock>) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("users.json");
    let mock = Mock::default();
    let bridge = Bridge::new(mock.clone(), file.clone());
    (dir, file, mock, bridge)
}

#[test]
fn profile_created_then_reused_from_the_users_file() {
    use std::os::unix::fs::PermissionsExt;
    let (_dir, file, first, bridge) = bridge();
    bridge.contacts("alice", "Alice").unwrap();
    let commands = first.recorded();
    assert!(commands[0].starts_with("/_create user "), "{commands:?}");
    assert_eq!(commands[1..], ["/_user 4", "/_contacts 4"]);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), r#"{"alice":4}"#);
    let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);

    let second = Mock::default();
    let bridge = Bridge::new(second.clone(), file);
    bridge.contacts("alice", "Alice").unwrap();
    assert_eq!(second.recorded(), ["/_user 4", "/_contacts 4"]);
}

#[test]
fn a_users_file_that_cannot_be_read_stops_the_call() {
    let (_dir, file, mock, bridge) = bridge();
    std::fs::create_dir(&file).unwrap();
    let refused = bridge.contacts("alice", "Alice");
    assert!(matches!(refused, Err(Error::Storage)));
    assert_eq!(mock.recorded(), [""; 0]);
}

#[test]
fn what_breaks_a_rule_is_refused_without_sending_anything() {
    let (_dir, file, mock, bridge) = bridge();
    let chat = ChatRef::Contact(3);
    let nobody = ChatRef::Contact(-1);
    let long = "a".repeat(Limit::TextChars.most() + 1);
    let refused = [
        bridge
            .connect("alice", "Alice", "http://example.com/i#x")
            .err(),
        bridge.create_group("alice", "Alice", "a\nb").err(),
        bridge.messages("alice", "Alice", nobody, None).err(),
        bridge.messages("alice", "Alice", chat, Some(-1)).err(),
        bridge.send("alice", "Alice", chat, "").err(),
        bridge.send("alice", "Alice", chat, &long).err(),
        bridge.send("alice", "Alice", nobody, "hello").err(),
    ];
    for why in refused {
        assert!(matches!(why, Some(Error::Invalid(_))), "{why:?}");
    }
    assert_eq!(mock.recorded(), [""; 0]);
    assert!(!file.exists());
}

#[test]
fn ws_transport_refuses_non_loopback_address() {
    for addr in ["192.0.2.1:5225", "example.com:5225"] {
        let refused = WsTransport::new(addr.to_string()).call("/users");
        assert!(matches!(refused, Err(Error::NotLoopback)));
    }
}
