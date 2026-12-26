use alloc::vec::Vec;

use serde_json::{json, Value};

use super::Editor;

#[test]
fn the_first_request_is_initialize_and_only_once() {
    let mut editor = Editor::new();
    let early = editor.ask("textDocument/hover", &json!({}));
    assert_eq!(early["error"]["code"], -32002);
    let answer = editor.ask("initialize", &json!({ "capabilities": {} }));
    let can = &answer["result"]["capabilities"];
    assert_eq!(can["textDocumentSync"]["change"], 1);
    assert_eq!(
        can["completionProvider"]["triggerCharacters"],
        json!([".", "\"", "'", "<", " ", "-", "\\", "[", "#"])
    );
    assert_eq!(answer["result"]["serverInfo"]["name"], "losos");
    let again = editor.ask("initialize", &json!({ "capabilities": {} }));
    assert_eq!(again["error"]["code"], -32600);
}

#[test]
fn an_editor_leaves_in_order_or_not() {
    let mut editor = Editor::started(true);
    assert_eq!(editor.server.left(), None);
    assert_eq!(editor.ask("shutdown", &Value::Null)["result"], Value::Null);
    assert_eq!(
        editor.ask("shutdown", &Value::Null)["error"]["code"],
        -32600
    );
    editor.tell("exit", &Value::Null);
    assert_eq!(editor.server.left(), Some(true));

    let mut rude = Editor::started(true);
    rude.tell("exit", &Value::Null);
    assert_eq!(rude.server.left(), Some(false));
}

#[test]
fn what_it_does_not_know_is_refused_or_passed_over() {
    let mut editor = Editor::started(true);
    let unknown = editor.ask("textDocument/rename", &json!({}));
    assert_eq!(unknown["error"]["code"], -32601);
    let nowhere = editor.ask(
        "textDocument/hover",
        &json!({ "textDocument": { "uri": "file:///b" } }),
    );
    assert_eq!(nowhere["error"]["code"], -32602);
    let told = editor.tell("$/cancelRequest", &json!({ "id": 1 }));
    assert_eq!(told, Vec::<Value>::new());
    let answer = json!({ "jsonrpc": "2.0", "id": 1, "result": null });
    assert_eq!(editor.server.hear(&answer), Vec::<Value>::new());
    let odd = editor.server.hear(&json!([1]));
    assert_eq!(odd[0]["error"]["code"], -32600);
}

#[test]
fn mistakes_follow_the_text_until_it_closes() {
    let mut editor = Editor::started(true);
    let flaws = editor.open("rule \"Long\" {\n    password.lenght() > 2\n}");
    assert_eq!(flaws[0]["severity"], 1);
    let start = json!({ "line": 1, "character": 13 });
    let end = json!({ "line": 1, "character": 19 });
    assert_eq!(flaws[0]["range"], json!({ "start": start, "end": end }));

    let uri = json!({ "uri": "file:///a.losos-rules", "version": 2 });
    let changes = json!([{ "text": "rule" }, { "text": "rule \"Long\" { password.len() > 2 }" }]);
    let told = editor.tell(
        "textDocument/didChange",
        &json!({ "textDocument": uri, "contentChanges": changes }),
    );
    assert_eq!(told[0]["params"]["diagnostics"], json!([]));

    editor.open("rule");
    let told = editor.tell("textDocument/didClose", &json!({ "textDocument": uri }));
    assert_eq!(told[0]["params"]["diagnostics"], json!([]));
    let closed = editor.tell("textDocument/didClose", &json!({ "textDocument": uri }));
    assert_eq!(closed, Vec::<Value>::new());
}

#[test]
fn a_mistake_that_shows_only_when_a_rule_runs_is_told() {
    let mut editor = Editor::started(true);
    assert_eq!(editor.open("  \n"), json!([]));
    assert_eq!(editor.open("let a = 1;").as_array().map(Vec::len), Some(1));
    let late = editor.open("rule \"A number\" { password.len() }");
    assert_eq!(
        late[0]["message"],
        "the rule \"A number\" has to end in something true or false"
    );
}
