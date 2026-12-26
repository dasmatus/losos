use alloc::{boxed::Box, format, string::String, vec::Vec};

use losos_editor_core::Language;
use losos_password_rules_core::Written;
use losos_yaml_help_core::{Kind, YamlFile};
use serde_json::{json, Value};

use crate::{Host, Server};

mod answers;
mod conversation;

/// Names the key and the language it was asked in.
struct Named(String);

impl Host for Named {
    fn read(&self, _uri: &str, text: String) -> Box<dyn Language> {
        if text.starts_with("services:") {
            return Box::new(YamlFile::new(Kind::Compose, text));
        }
        Box::new(Written::new(text, 1_766_700_000))
    }

    fn says(&self, key: &str, _holes: &[(&'static str, String)]) -> String {
        format!("{key} in {}", self.0)
    }

    fn speak(&mut self, locale: &str) {
        self.0 = String::from(locale);
    }
}

/// An editor with one script open.
struct Editor {
    server: Server<Named>,
}

impl Editor {
    fn new() -> Editor {
        Editor {
            server: Server::new(Named(String::from("en")), "1"),
        }
    }

    fn started(snippets: bool) -> Editor {
        let mut editor = Editor::new();
        let item = json!({ "completionItem": { "snippetSupport": snippets } });
        let capabilities = json!({ "textDocument": { "completion": item } });
        editor.ask(
            "initialize",
            &json!({ "capabilities": capabilities, "locale": "sk" }),
        );
        editor.tell("initialized", &json!({}));
        editor
    }

    fn ask(&mut self, method: &str, params: &Value) -> Value {
        let message = json!({ "jsonrpc": "2.0", "id": 7, "method": method, "params": params });
        let mut answers = self.server.hear(&message);
        assert_eq!(answers.len(), 1, "{method} got {answers:?}");
        assert_eq!(answers[0]["id"], 7);
        answers.remove(0)
    }

    fn tell(&mut self, method: &str, params: &Value) -> Vec<Value> {
        let message = json!({ "jsonrpc": "2.0", "method": method, "params": params });
        self.server.hear(&message)
    }

    /// Opens a script and gives back the mistakes shown in it.
    fn open(&mut self, script: &str) -> Value {
        let document = json!({ "uri": "file:///a.losos-rules", "text": script });
        let mut told = self.tell("textDocument/didOpen", &json!({ "textDocument": document }));
        assert_eq!(told.len(), 1);
        assert_eq!(told[0]["method"], "textDocument/publishDiagnostics");
        told.remove(0)["params"]["diagnostics"].take()
    }

    /// Asks about a place in the open script.
    fn at(&mut self, method: &str, line: usize, character: usize) -> Value {
        let params = json!({
            "textDocument": { "uri": "file:///a.losos-rules" },
            "position": { "line": line, "character": character },
        });
        self.ask(method, &params)["result"].take()
    }

    /// Asks for the list as an editor does after a letter it listens for.
    fn typed(&mut self, trigger: &str, line: usize, character: usize) -> Value {
        let params = json!({
            "textDocument": { "uri": "file:///a.losos-rules" },
            "position": { "line": line, "character": character },
            "context": { "triggerKind": 2, "triggerCharacter": trigger },
        });
        self.ask("textDocument/completion", &params)["result"].take()
    }
}
