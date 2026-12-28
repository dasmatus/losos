//! `losos lsp` in a folder of notes, in a wiki and in other Markdown.

use super::Editor;
use crate::common::Client;
use serde_json::{json, Value};

/// A folder with a file in it for each name.
struct Folder {
    root: tempfile::TempDir,
}

impl Folder {
    fn new(files: &[(&str, &str)]) -> Folder {
        let root = tempfile::tempdir().expect("a folder");
        for (name, text) in files {
            let path = root.path().join(name);
            let folder = path.parent().expect("a folder");
            std::fs::create_dir_all(folder).expect("a folder");
            std::fs::write(path, text).expect("a file");
        }
        Folder { root }
    }

    /// The names offered at the end of a text, after the letter just typed.
    fn offers(&self, name: &str, text: &str) -> Vec<String> {
        let uri = format!("file://{}", self.root.path().join(name).display());
        let line = text.matches('\n').count();
        let last = text.lines().next_back().unwrap_or_default();
        let document = json!({ "uri": uri, "text": text });
        let at = json!({
            "textDocument": { "uri": uri },
            "position": { "line": line, "character": last.encode_utf16().count() },
            "context": { "triggerKind": 2, "triggerCharacter": last.chars().next_back() },
        });
        let sent = Editor::new("en")
            .tell("textDocument/didOpen", &json!({ "textDocument": document }))
            .ask(2, "textDocument/completion", &at)
            .leave()
            .sent;
        let heard = Editor::heard(Client::new().run(&["lsp"], &sent).out());
        let offers = heard[2]["result"].as_array().cloned().unwrap_or_default();
        let labels = offers.iter().map(|offer| &offer["label"]);
        labels
            .filter_map(Value::as_str)
            .map(ToString::to_string)
            .collect()
    }
}

#[test]
fn a_note_is_offered_the_notes_headings_and_tags_of_its_folder() {
    let folder = Folder::new(&[
        (".obsidian/app.json", "{}"),
        (".trash/Gone.md", "#gone"),
        (
            "Garden/Compost.md",
            "---\naliases: [Heap]\n---\n# Layers\n#beds",
        ),
        ("bed.png", ""),
    ]);
    let offers = |text| folder.offers("Today.md", text);
    assert_eq!(offers("See [["), ["Compost", "Heap", "bed.png"]);
    assert_eq!(offers("[[Heap#"), ["Layers"]);
    assert_eq!(offers("A bed #"), ["beds"]);
    assert_eq!(offers("losos."), Vec::<String>::new());
    assert_eq!(offers("```js\nlosos."), Vec::<String>::new());
}

#[test]
fn a_note_without_a_vault_knows_the_notes_beside_it() {
    let folder = Folder::new(&[("Compost.note", "")]);
    assert_eq!(folder.offers("Today.note", "[["), ["Compost"]);
}

#[test]
fn a_clone_of_a_wiki_offers_its_pages() {
    let folder = Folder::new(&[
        ("garden.wiki/Home.md", ""),
        ("garden.wiki/_Sidebar.md", ""),
        ("garden.wiki/Guides/Getting-started.md", ""),
    ]);
    let offers = folder.offers("garden.wiki/Guides/Beds.md", "[[");
    assert_eq!(offers, ["Guides/Getting started", "Home"]);
}

#[test]
fn other_markdown_gets_help_in_code_blocks_alone() {
    let folder = Folder::new(&[("Other.md", "#tag")]);
    for name in ["README.md", "Letter.paper"] {
        let offers = |text| folder.offers(name, text);
        assert_eq!(offers("[["), Vec::<String>::new());
        assert_eq!(offers("a #"), Vec::<String>::new());
        assert_eq!(offers("losos."), Vec::<String>::new());
        assert!(offers("```js\nlosos.").contains(&"metric".to_string()));
        assert_eq!(offers("```js\nlosos.metric[").len(), 0);
        let rules = "```rhai\nrule \"long\" { password.";
        assert!(offers(rules).contains(&"len".to_string()), "{name}");
    }
}

#[test]
fn a_file_that_is_nowhere_is_still_read() {
    let folder = Folder::new(&[]);
    assert_eq!(folder.offers("gone/New.note", "[["), Vec::<String>::new());
}
