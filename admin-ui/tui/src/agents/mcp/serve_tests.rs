use super::*;
use crate::problem::Problem;
use std::sync::{Arc, Mutex};

/// A box that answers from a table and remembers what it was asked.
struct Table {
    asked: Arc<Mutex<Vec<String>>>,
}

impl Transport for Table {
    fn request(&self, method: &str, path: &str, _body: Value) -> Result<Answer> {
        self.asked.lock().unwrap().push(format!("{method} {path}"));
        let (status, body) = match path {
            "/api/me" => (200, json!({ "name": "matus", "admin": true })),
            p if p.starts_with("/api/repos/text") => {
                (200, json!({ "available": false, "reason": "noGit" }))
            }
            p if p.starts_with("/api/cloud/files") => (
                200,
                json!({ "path": "/", "entries": [{ "name": "notes.md" }] }),
            ),
            _ => (403, json!({ "error": "this token cannot reach that" })),
        };
        Ok(Answer {
            status,
            body,
            sealed: true,
        })
    }
}

fn server(asked: &Arc<Mutex<Vec<String>>>, connects: &Arc<Mutex<u32>>) -> Server<'static> {
    let asked = asked.clone();
    let connects = connects.clone();
    Server::new(Box::new(move || {
        *connects.lock().unwrap() += 1;
        Ok(Box::new(Table {
            asked: asked.clone(),
        }) as Box<dyn Transport>)
    }))
}

fn talk(server: &mut Server<'_>, lines: &[Value]) -> Vec<Value> {
    let input: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    let mut out = Vec::new();
    server.serve(input.as_bytes(), &mut out).unwrap();
    String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn a_session_as_an_agent_tool_runs_it() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let connects = Arc::new(Mutex::new(0));
    let mut s = server(&asked, &connects);
    let answers = talk(
        &mut s,
        &[
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
                    "protocolVersion": "2025-06-18", "capabilities": {},
                    "clientInfo": { "name": "test", "version": "1" } } }),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
            json!({ "jsonrpc": "2.0", "id": "three", "method": "tools/call", "params": {
                    "name": "whoami", "arguments": {} } }),
            json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {
                    "name": "cloud_list_folder", "arguments": { "path": "/" } } }),
            json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {
                    "name": "git_search_code", "arguments": { "query": "main" } } }),
            json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": {
                    "name": "cloud_find_files", "arguments": {} } }),
            json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {
                    "name": "delete_everything", "arguments": {} } }),
            json!({ "jsonrpc": "2.0", "id": 8, "method": "resources/list" }),
            json!({ "jsonrpc": "2.0", "id": 9, "method": "ping" }),
        ],
    );
    // The notification got no answer: nine requests, nine answers.
    assert_eq!(answers.len(), 9);
    let init = &answers[0]["result"];
    assert_eq!(init["protocolVersion"], "2025-06-18");
    assert_eq!(init["serverInfo"]["name"], "losos");
    assert!(init["capabilities"]["tools"].is_object());

    let tools = answers[1]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), MCP_TOOLS.len());
    assert!(tools
        .iter()
        .all(|t| t["annotations"]["readOnlyHint"] == true && t["inputSchema"]["type"] == "object"));

    assert_eq!(answers[2]["id"], "three");
    assert_eq!(answers[2]["result"]["isError"], false);
    assert_eq!(answers[2]["result"]["structuredContent"]["name"], "matus");
    assert!(answers[2]["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("matus"));

    assert_eq!(answers[3]["result"]["isError"], false);
    assert_eq!(
        answers[4]["result"]["isError"], true,
        "a search that is off"
    );
    assert_eq!(answers[5]["result"]["isError"], true, "a missing argument");
    assert_eq!(answers[6]["error"]["code"], -32602);
    assert_eq!(answers[7]["error"]["code"], -32601);
    assert_eq!(answers[8]["result"], json!({}));

    // One connection for every call, made at the first call; a bad
    // argument never reached the box.
    assert_eq!(*connects.lock().unwrap(), 1);
    assert_eq!(
        *asked.lock().unwrap(),
        vec![
            "GET /api/me",
            "GET /api/cloud/files?path=%2F",
            "GET /api/repos/text?q=main"
        ]
    );
}

#[test]
fn an_unknown_version_gets_the_newest_and_junk_gets_errors() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let connects = Arc::new(Mutex::new(0));
    let mut s = server(&asked, &connects);
    let a = s
        .handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
                "params": { "protocolVersion": "1999-01-01" } }))
        .unwrap();
    assert_eq!(a["result"]["protocolVersion"], PROTOCOL_VERSIONS[0]);
    assert_eq!(s.handle_line("{not json").unwrap()["error"]["code"], -32700);
    assert_eq!(
        s.handle_line(r#"{"jsonrpc":"2.0","id":3}"#).unwrap()["error"]["code"],
        -32600
    );
    assert!(s
        .handle_line(r#"{"jsonrpc":"2.0","id":3,"result":{}}"#)
        .is_none());
    let batch = s
        .handle_line(r#"[{"jsonrpc":"2.0","id":1,"method":"ping"},{"jsonrpc":"2.0","method":"x"}]"#)
        .unwrap();
    assert_eq!(batch.as_array().unwrap().len(), 1);
}

#[test]
fn a_box_out_of_reach_is_a_tool_error_and_is_tried_again() {
    let tries = Arc::new(Mutex::new(0));
    let counted = tries.clone();
    let mut s = Server::new(Box::new(move || {
        *counted.lock().unwrap() += 1;
        Err(Problem::new("losos::agents", "no companion").help("run losos agents install"))
    }));
    for id in 1..=2 {
        let a = s
            .handle(&json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call",
                    "params": { "name": "box_status" } }))
            .unwrap();
        assert_eq!(a["result"]["isError"], true);
        assert_eq!(
            a["result"]["content"][0]["text"],
            "no companion run losos agents install"
        );
    }
    assert_eq!(*tries.lock().unwrap(), 2);
}
