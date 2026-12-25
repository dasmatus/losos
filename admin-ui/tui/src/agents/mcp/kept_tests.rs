//! The list of tools kept on this computer for a box out of reach.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use super::serve_tests::{call, server};
use super::Server;
use crate::problem::Problem;

/// A server whose box cannot be reached, with `kept` as its last list.
fn away(kept: PathBuf) -> Server<'static> {
    Server::new(Box::new(|| Err(Problem::new("losos::agents", "offline")))).keeping(kept)
}

fn list() -> Value {
    json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" })
}

#[test]
fn the_last_list_is_kept_for_a_box_out_of_reach() {
    let dir = tempfile::tempdir().unwrap();
    let kept = dir.path().join("tools.json");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let connects = Arc::new(Mutex::new(0));
    let mut s = server(&asked, &connects).keeping(kept.clone());
    assert_eq!(
        s.handle(&list()).unwrap()["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        4
    );

    let mut alone = Server::new(Box::new(|| {
        Err(Problem::new("losos::agents", "no companion").help("run losos agents install"))
    }));
    assert_eq!(
        alone.handle(&list()).unwrap()["error"]["message"],
        "no companion run losos agents install"
    );
    let mut away = self::away(kept);
    assert_eq!(
        away.handle(&list()).unwrap()["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    let answer = away.handle(&call(2, "whoami", &json!({}))).unwrap();
    assert_eq!(answer["result"]["content"][0]["text"], "offline");
}

#[test]
fn a_list_with_no_tool_to_call_gives_way_to_what_is_wrong() {
    let dir = tempfile::tempdir().unwrap();
    let kept = dir.path().join("tools.json");
    // As the older client saved it: a route for each tool, no document.
    let older = json!({ "tools": [{ "name": "whoami", "inputSchema": { "type": "object" },
        "_meta": { "losos/method": "GET", "losos/path": "/api/me", "losos/kind": "read" } }] });
    for text in [older.to_string(), r#"{ "tools": [] }"#.into(), "{".into()] {
        std::fs::write(&kept, &text).unwrap();
        let mut away = away(kept.clone());
        let listed = away.handle(&list()).unwrap();
        assert_eq!(listed["error"]["message"], "offline", "{text}");
        let called = away.handle(&call(2, "whoami", &json!({}))).unwrap();
        assert_eq!(called["result"]["isError"], true, "{text}");
        assert_eq!(called["result"]["content"][0]["text"], "offline", "{text}");
    }
}

#[test]
fn a_failed_list_is_asked_for_again() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let table = asked.clone();
    let mut tries = 0;
    let mut late = Server::new(Box::new(move || {
        tries += 1;
        if tries == 1 {
            return Err(Problem::new("losos::agents", "offline"));
        }
        Ok(Box::new(super::serve_tests::Table {
            asked: table.clone(),
        }))
    }));
    assert_eq!(late.handle(&list()).unwrap()["error"]["message"], "offline");
    let listed = late.handle(&list()).unwrap();
    assert_eq!(listed["result"]["tools"].as_array().unwrap().len(), 4);
}
