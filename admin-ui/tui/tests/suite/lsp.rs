//! `losos lsp`: a whole conversation with an editor over stdin and stdout,
//! with no box signed in. The browser's build has no such command.

#![cfg(not(target_arch = "wasm32"))]

use crate::common::Client;
use losos::i18n;
use losos_code_help_core::Keys;
use losos_password_rules_core::Word;
use losos_settings_help_core::Keys as SettingsKeys;
use serde_json::{json, Value};

mod notes;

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
fn everything_the_languages_describe_has_words_in_every_language() {
    let words = Word::all().map(|word| format!("passwordRules.word.{}", word.name()));
    for key in words
        .chain(Keys::all())
        .chain(SettingsKeys::all())
        .chain(losos_yaml_help_core::Keys::all())
        .chain(losos_formula_help_core::Keys::all())
    {
        for locale in i18n::Locale::ALL {
            let says = i18n::template(&key, &[], locale);
            assert_ne!(says, key, "no description in {locale:?}");
        }
    }
}

#[test]
fn a_file_is_read_by_its_name_with_the_files_beside_it() {
    let folder = tempfile::tempdir().expect("a folder");
    std::fs::write(folder.path().join("data.json"), "{}").expect("a file");
    let uri = |name: &str| format!("file://{}", folder.path().join(name).display());
    let ask = |name: &str, text: &str, character: usize| {
        let document = json!({ "uri": uri(name), "text": text });
        let at = json!({
            "textDocument": { "uri": uri(name) },
            "position": { "line": 0, "character": character },
        });
        let sent = Editor::new("en")
            .tell("textDocument/didOpen", &json!({ "textDocument": document }))
            .ask(2, "textDocument/completion", &at)
            .leave()
            .sent;
        Editor::heard(Client::new().run(&["lsp"], &sent).out())
    };
    let first = |heard: &[Value]| heard[2]["result"][0]["label"].clone();
    assert_eq!(first(&ask("main.js", "losos.file(\"\")", 12)), "data.json");
    assert_eq!(first(&ask("app.jsx", "<", 1)), "Page");
    assert_eq!(first(&ask("overview.mdx", "<", 1)), "Applying");
    assert_eq!(first(&ask("compose.yaml", "", 0)), "x-losos");
    assert_eq!(
        first(&ask("user-data", "#cloud-config", 0)),
        "#cloud-config"
    );
    let tex = ask("notes.tex", "$\\fra$", 5);
    assert_eq!(first(&tex), "\\frac");
    let heard = ask("main.js", "losos.theem;", 0);
    let flaw = &heard[1]["params"]["diagnostics"][0];
    assert_eq!(flaw["message"], "theem does not exist here.");
    let heard = ask("overview.mdx", "<Disk />", 0);
    assert_ne!(heard[1]["params"]["diagnostics"], json!([]));
    assert_eq!(first(&ask("a.json", "[{\"kind\": 1}, {}]", 15)), "\"kind\"");
    assert_eq!(first(&ask("run.sh", "ec", 2)), "if");
    let whole = "{ losos.gpu.enable = 1; }";
    let flaws = |name: &str| ask(name, whole, 0)[1]["params"]["diagnostics"].clone();
    assert_eq!(
        flaws("overrides.nix")[0]["message"],
        "Must be true or false."
    );
    assert_eq!(flaws("other.nix"), json!([]));
    assert_eq!(first(&ask("overrides.nix", whole, 21)), "false");
}
