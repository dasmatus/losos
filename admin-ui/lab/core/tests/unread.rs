//! What a file holds that Diagrams cannot draw goes back into the file.

mod support;

use serde_json::{json, Value};
use support::Page;

/// One card Diagrams draws, one of a kind it does not know, one with no
/// size, and an arrow from the first to each.
fn newer() -> Value {
    json!({
        "nodes": [
            { "id": "a", "type": "text", "text": "Known", "x": 0, "y": 0, "width": 10, "height": 10 },
            { "id": "b", "type": "video", "url": "clip.webm", "x": 40, "y": 0, "width": 10, "height": 10 },
            { "id": "c", "type": "text", "text": "No size" },
        ],
        "edges": [
            { "id": "e1", "fromNode": "a", "toNode": "b" },
            { "id": "e2", "fromNode": "a", "toNode": "c" },
        ],
    })
}

#[test]
fn a_saved_file_keeps_what_was_not_drawn() {
    let mut page = Page::new();
    assert_eq!(page.open(&newer(), "x.canvas")["skipped"], json!(4));
    assert_eq!(page.nodes().len(), 1, "only the known card is drawn");
    assert_eq!(page.node("b"), Value::Null);
    let added = page.text_card(100, 0, "Added");
    page.arrow("a", &added);
    assert_eq!(page.edges().len(), 1);
    let saved = page.file();
    assert_eq!(saved["nodes"].as_array().map(Vec::len), Some(4));
    for left_out in [&newer()["nodes"][1], &newer()["nodes"][2]] {
        assert!(saved["nodes"]
            .as_array()
            .is_some_and(|n| n.contains(left_out)));
    }
    for left_out in [&newer()["edges"][0], &newer()["edges"][1]] {
        assert!(saved["edges"]
            .as_array()
            .is_some_and(|n| n.contains(left_out)));
    }
}

#[test]
fn a_shared_text_keeps_it_too() {
    let mut page = Page::new();
    let text = newer().to_string();
    assert_eq!(
        Page::read(&page.core_mut().sync(&text)),
        json!({ "skipped": 4 })
    );
    let once = page.file();
    assert_eq!(once["nodes"], newer()["nodes"]);
    assert_eq!(once["edges"], newer()["edges"]);
    page.core_mut().sync(&once.to_string());
    assert_eq!(page.file(), once, "read again, it is the same document");
}

#[test]
fn another_file_starts_without_it() {
    let mut page = Page::new();
    page.open(&newer(), "x.canvas");
    page.open(&json!({}), "empty.canvas");
    assert_eq!(page.file()["nodes"], json!([]));
    page.open(&newer(), "x.canvas");
    page.core_mut().start_new();
    assert_eq!(page.file()["nodes"], json!([]));
}
