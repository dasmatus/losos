use super::*;
use crate::envelope::{Answer, Call};
use crate::problem::Problem;
use std::sync::{Arc, Mutex};

/// A box that answers from a table and remembers what it was asked.
pub(super) struct Table {
    pub(super) asked: Arc<Mutex<Vec<String>>>,
}

/// Three tools as the box lists them: a read, a write and a destructive one.
pub(super) fn listing() -> Value {
    let tool = |name: &str, method: &str, path: &str, kind: &str, query: Value, required: Value| {
        json!({ "name": name, "description": name, "inputSchema": {
            "type": "object", "required": required, "properties": {
                "id": {}, "q": {}, "body": {}, "confirm": {} } },
            "_meta": { "losos/method": method, "losos/path": path, "losos/kind": kind,
                       "losos/query": query, "losos/rawBody": false } })
    };
    json!({ "tools": [
        tool("whoami", "GET", "/api/me", "read", json!([]), json!([])),
        tool("search", "GET", "/api/search", "read", json!(["q"]), json!(["q"])),
        tool("look_update", "POST", "/api/look", "write", json!([]), json!(["body"])),
        tool("mail_message_remove", "DELETE", "/api/mail/messages/{id}", "destructive",
             json!([]), json!(["id", "confirm"])),
    ] })
}

impl Transport for Table {
    fn request(&self, method: &str, path: &str, body: Value) -> Result<Answer> {
        self.call(&Call {
            method: method.into(),
            path: path.into(),
            body,
            raw: false,
            confirm: None,
        })
    }

    fn call(&self, call: &Call) -> Result<Answer> {
        let confirm = call
            .confirm
            .as_ref()
            .map(|c| format!(" confirm={c}"))
            .unwrap_or_default();
        let (method, path, body) = (&call.method, call.path.as_str(), &call.body);
        self.asked
            .lock()
            .unwrap()
            .push(format!("{method} {path} {body}{confirm}"));
        let (status, body) = match path {
            "/api/agents/tools" => (200, listing()),
            "/api/me" => (200, json!({ "name": "matus" })),
            p if p.starts_with("/api/search") => (200, json!({ "available": false })),
            "/api/look" => (403, json!({ "error": "your AI tools only read" })),
            _ => (200, json!({ "ok": true })),
        };
        Ok(Answer {
            status,
            body,
            sealed: false,
        })
    }
}

pub(super) fn server(
    asked: &Arc<Mutex<Vec<String>>>,
    connects: &Arc<Mutex<u32>>,
) -> Server<'static> {
    let (asked, connects) = (asked.clone(), connects.clone());
    Server::new(Box::new(move || {
        *connects.lock().unwrap() += 1;
        Ok(Box::new(Table {
            asked: asked.clone(),
        }) as Box<dyn Transport>)
    }))
}

pub(super) fn talk(server: &mut Server<'_>, lines: &[Value]) -> Vec<Value> {
    let input: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    let mut out = Vec::new();
    server.serve(input.as_bytes(), &mut out).unwrap();
    let out = String::from_utf8(out).unwrap();
    out.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

pub(super) fn call(id: u32, name: &str, arguments: &Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call",
            "params": { "name": name, "arguments": arguments } })
}

#[test]
fn the_box_lists_the_tools_and_answers_each_call() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let connects = Arc::new(Mutex::new(0));
    let mut s = server(&asked, &connects);
    let answers = talk(
        &mut s,
        &[
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
                "protocolVersion": "2025-06-18", "capabilities": {} } }),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
            call(3, "whoami", &json!({})),
            call(4, "search", &json!({ "q": "salmon run" })),
            call(5, "search", &json!({})),
            call(6, "look_update", &json!({ "body": { "veil": 40 } })),
            call(7, "mail_message_remove", &json!({ "id": "m1" })),
            call(
                8,
                "mail_message_remove",
                &json!({ "id": "m1", "confirm": "mail_message_remove" }),
            ),
            call(
                9,
                "mail_message_remove",
                &json!({ "id": "../x", "confirm": "mail_message_remove" }),
            ),
            call(10, "delete_everything", &json!({})),
            json!({ "jsonrpc": "2.0", "id": 11, "method": "resources/list" }),
        ],
    );
    assert_eq!(answers.len(), 11, "the notification got no answer");
    assert_eq!(answers[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(answers[1]["result"]["tools"].as_array().unwrap().len(), 4);
    assert_eq!(answers[2]["result"]["structuredContent"]["name"], "matus");
    assert_eq!(
        answers[3]["result"]["isError"], true,
        "a search that is off"
    );
    assert_eq!(answers[4]["result"]["isError"], true, "a missing argument");
    let refused = answers[5]["result"]["content"][0]["text"].as_str().unwrap();
    assert!(refused.contains("only read"), "{refused}");
    let unconfirmed = answers[6]["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        unconfirmed.contains("ask the person first"),
        "{unconfirmed}"
    );
    assert_eq!(answers[7]["result"]["isError"], false);
    assert_eq!(
        answers[8]["result"]["isError"], true,
        "a path that steps out"
    );
    assert_eq!(answers[9]["error"]["code"], -32602);
    assert_eq!(answers[10]["error"]["code"], -32601);

    // One connection, the list asked once; nothing wrong reached the box.
    assert_eq!(*connects.lock().unwrap(), 1);
    assert_eq!(
        *asked.lock().unwrap(),
        vec![
            "GET /api/agents/tools null",
            "GET /api/me null",
            "GET /api/search?q=salmon+run null",
            r#"POST /api/look {"veil":40}"#,
            "DELETE /api/mail/messages/m1 null confirm=mail_message_remove",
        ]
    );
}

#[test]
fn the_last_list_is_kept_for_a_box_out_of_reach() {
    let dir = tempfile::tempdir().unwrap();
    let kept = dir.path().join("tools.json");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let connects = Arc::new(Mutex::new(0));
    let mut s = server(&asked, &connects).keeping(kept.clone());
    let list = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
    assert_eq!(
        s.handle(&list).unwrap()["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        4
    );

    let mut away = Server::new(Box::new(|| {
        Err(Problem::new("losos::agents", "no companion").help("run losos agents install"))
    }));
    assert_eq!(
        away.handle(&list).unwrap()["error"]["message"],
        "no companion run losos agents install"
    );
    let mut away =
        Server::new(Box::new(|| Err(Problem::new("losos::agents", "offline")))).keeping(kept);
    assert_eq!(
        away.handle(&list).unwrap()["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    let answer = away.handle(&call(2, "whoami", &json!({}))).unwrap();
    assert_eq!(answer["result"]["content"][0]["text"], "offline");
}
