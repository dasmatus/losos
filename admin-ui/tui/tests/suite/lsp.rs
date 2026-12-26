//! `losos lsp`: a whole conversation with an editor over stdin and stdout,
//! with no box signed in. The browser's build has no such command.

#![cfg(not(target_arch = "wasm32"))]

use crate::common::Client;
use losos::i18n;
use losos_password_rules_core::Word;
use serde_json::{json, Value};

/// The messages an editor sends, framed.
struct Editor {
    sent: String,
}

impl Editor {
    fn new(locale: &str) -> Editor {
        let editor = Editor {
            sent: String::new(),
        };
        editor
            .ask(
                1,
                "initialize",
                &json!({ "capabilities": {}, "locale": locale }),
            )
            .tell("initialized", &json!({}))
    }

    fn framed(mut self, message: &Value) -> Editor {
        let body = message.to_string();
        let frame = format!("Content-Length: {}\r\n\r\n{body}", body.len());
        self.sent.push_str(&frame);
        self
    }

    fn ask(self, id: u32, method: &str, params: &Value) -> Editor {
        self.framed(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))
    }

    fn tell(self, method: &str, params: &Value) -> Editor {
        self.framed(&json!({ "jsonrpc": "2.0", "method": method, "params": params }))
    }

    fn open(self, script: &str) -> Editor {
        let document = json!({ "uri": "file:///a", "text": script });
        self.tell("textDocument/didOpen", &json!({ "textDocument": document }))
    }

    fn leave(self) -> Editor {
        self.ask(9, "shutdown", &Value::Null)
            .tell("exit", &Value::Null)
    }

    /// Every message in what the server wrote.
    fn heard(mut written: &str) -> Vec<Value> {
        let mut messages = Vec::new();
        while let Some((header, rest)) = written.split_once("\r\n\r\n") {
            let length = header.strip_prefix("Content-Length: ").expect("a length");
            let (body, after) = rest.split_at(length.parse().expect("a number"));
            messages.push(serde_json::from_str(body).expect("JSON"));
            written = after;
        }
        assert_eq!(written, "");
        messages
    }
}

#[test]
fn an_editor_is_answered_in_its_own_language_without_a_box() {
    let at = json!({ "textDocument": { "uri": "file:///a" }, "position": { "line": 0, "character": 13 } });
    let sent = Editor::new("sk")
        .open("rule \"ž\" { password.len() }")
        .ask(2, "textDocument/hover", &at)
        .leave()
        .sent;
    let run = Client::new().run(&["lsp"], &sent);
    assert_eq!(run.code(), 0, "{}", *run.err());
    let heard = Editor::heard(run.out());
    assert_eq!(heard.len(), 4);
    assert_eq!(heard[0]["result"]["serverInfo"]["version"], losos::VERSION);
    assert_eq!(heard[1]["params"]["diagnostics"][0]["source"], "losos");
    let word = i18n::template("passwordRules.word.password", &[], i18n::Locale::Sk);
    let text = heard[2]["result"]["contents"]["value"]
        .as_str()
        .expect("a text");
    assert!(text.ends_with(&word), "{text}");

    // A language chosen on the command line is kept.
    let chosen = Client::new().run(&["lsp", "--lang", "de"], &sent);
    let word = i18n::template("passwordRules.word.password", &[], i18n::Locale::De);
    assert!(Editor::heard(chosen.out())[2].to_string().contains(&word));
}

#[test]
fn an_editor_that_goes_without_a_word_ends_it_with_one() {
    let gone = Client::new().run(&["lsp"], &Editor::new("en").sent);
    assert_eq!(gone.code(), 1);
    let rude = Editor::new("en").tell("exit", &Value::Null).sent;
    assert_eq!(Client::new().run(&["lsp"], &rude).code(), 1);
}

#[test]
fn a_broken_message_is_refused_and_a_broken_frame_ends_it() {
    let sent = Editor::new("en").sent + "Content-Length: 2\r\n\r\n{]";
    let run = Client::new().run(&["lsp"], &sent);
    assert_eq!(Editor::heard(run.out())[1]["error"]["code"], -32700);
    for frame in [
        "Content-Length: 9\r\n\r\n{}",
        "Content-Length: many\r\n\r\n{}",
        "nonsense\r\n\r\n",
        "\r\n",
    ] {
        let run = Client::new().run(&["lsp"], frame);
        assert_eq!(run.code(), 1, "{frame}");
        assert!(run.err().contains("losos::lsp"), "{}", *run.err());
    }
}

#[test]
fn every_word_of_the_language_is_described() {
    for word in Word::all() {
        let key = format!("passwordRules.word.{}", word.name());
        for locale in i18n::Locale::ALL {
            assert_ne!(
                i18n::template(&key, &[], locale),
                key,
                "no description in {locale:?}"
            );
        }
    }
}
