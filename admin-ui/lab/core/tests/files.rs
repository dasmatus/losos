//! Files in and out: what Obsidian writes comes back whole, `LosOS`'s own
//! keys on device and machine cards stay, hostile files are cut down.

mod support;

use serde_json::{json, Value};
use support::Page;

/// A canvas as Obsidian writes one, with a plugin's keys on a card, an
/// arrow and the document, and a device card from an older `LosOS`.
fn obsidian() -> Value {
    json!({
      "nodes": [
        {"id":"6f0ad84f44ce9c17","type":"text","text":"# Plan\n\n- [ ] one","x":-220,"y":-120,"width":250,"height":140,"color":"1"},
        {"id":"a2c6b3d1e0f94e7b","type":"file","file":"Notes/Ideas.md","subpath":"#Later","x":120,"y":-120,"width":400,"height":400},
        {"id":"5bd3a0c2e8f71964","type":"link","url":"https://jsoncanvas.org","x":-220,"y":80,"width":250,"height":120},
        {"id":"0c7e5d9a8b6f4321","type":"group","label":"Inbox","x":-260,"y":-160,"width":820,"height":460,"background":"bg.png","backgroundStyle":"cover","color":"#ff8800"},
        {"id":"77aa","type":"text","text":"Shape","x":0,"y":400,"width":200,"height":120,"styleAttributes":{"shape":"diamond","border":"dashed"},"plugin":{"pinned":true}},
        {"id":"dev1","type":"text","text":"**mattbox**\nLosOS box","x":300,"y":400,"width":176,"height":72,"losos":{"device":{"type":"box","name":"mattbox","site":"home","power":true}}}
      ],
      "edges": [
        {"id":"e1","fromNode":"6f0ad84f44ce9c17","fromSide":"right","toNode":"a2c6b3d1e0f94e7b","toSide":"left","label":"see","color":"4"},
        {"id":"e2","fromNode":"5bd3a0c2e8f71964","toNode":"77aa","fromEnd":"arrow","toEnd":"none","styleAttributes":{"path":"dotted","pathfindingMethod":"square"},"seen":3},
        {"id":"e3","fromNode":"77aa","toNode":"dev1","toEnd":"none","losos":{"link":{"kind":"copper","fromPort":"eth0","toPort":"eth1"}}}
      ],
      "metadata":{"version":"1.0-1.0"}
    })
}

#[test]
fn obsidian_files_round_trip_whole() {
    let mut page = Page::new();
    assert_eq!(
        page.open(&obsidian(), "Plan.canvas"),
        json!({ "name": "Plan", "skipped": 0 })
    );
    let doc = page.file();
    let want = obsidian();
    assert_eq!(doc["nodes"], want["nodes"]);
    assert_eq!(doc["edges"], want["edges"]);
    assert_eq!(doc["metadata"], want["metadata"]);
    assert_eq!(doc["losos"]["name"], json!("Plan"));
    assert_eq!(
        Page::read(&page.core().export())["filename"],
        json!("Plan.canvasx")
    );
    let mut again = Page::new();
    again.open(&doc, "other.canvasx");
    assert_eq!(again.file(), doc, "opened again, it is the same document");
}

#[test]
fn every_arrow_has_a_path_and_heads() {
    let mut page = Page::new();
    page.open(&obsidian(), "Plan.canvas");
    let arrow_id = page.edges();
    assert_eq!(arrow_id.len(), 3);
    assert!(
        arrow_id[0]["path"]
            .as_str()
            .unwrap_or("")
            .starts_with("M30 -50 C"),
        "{}",
        arrow_id[0]["path"]
    );
    assert_eq!(arrow_id[0]["heads"].as_array().map(Vec::len), Some(1));
    assert_eq!(arrow_id[0]["heads"][0]["end"], json!("to"));
    assert!(
        arrow_id[1]["path"].as_str().unwrap_or("").contains(" L"),
        "a square route is straight lines"
    );
    assert_eq!(arrow_id[1]["heads"][0]["end"], json!("from"));
    assert_eq!(arrow_id[2]["heads"], json!([]), "a cable has no heads");
}

#[test]
fn hostile_canvases() {
    let mut page = Page::new();
    for text in ["[]", "\"x\"", "{\"nodes\": 3}", "{\"edges\": {}}", "nope"] {
        assert_eq!(
            Page::read(&page.core_mut().open(text, "x.canvas"))["error"],
            json!("notACanvas"),
            "{text}"
        );
    }
    let doc = json!({
        "nodes": [
            { "id": "a", "type": "text", "x": 0, "y": 0, "width": 10, "height": 10, "color": "javascript:alert(1)" },
            { "id": "a", "type": "text", "x": 0, "y": 0, "width": 10, "height": 10 },
            { "id": "b", "type": "script", "x": 0, "y": 0, "width": 10, "height": 10 },
            { "id": "c", "type": "text", "x": "0", "y": 0, "width": 10, "height": 10 },
            { "id": "d", "type": "text", "x": 1e300, "y": 0, "width": -5, "height": 10, "losos": { "device": { "type": "__proto__" } } },
        ],
        "edges": [
            { "id": "x1", "fromNode": "a", "toNode": "zz" },
            { "id": "x2", "fromNode": "a", "toNode": "d", "fromSide": "middle" },
            { "id": "x3", "fromNode": "a", "toNode": "d", "toEnd": "spear" },
        ],
    });
    // A second "a", one "script", one "c" with text for one number, an arrow to nowhere.
    assert_eq!(page.open(&doc, "x.canvas")["skipped"], json!(4));
    let card = page.nodes();
    assert_eq!(card.len(), 2);
    assert!(
        card[0].get("color").is_none(),
        "a colour that is not one is dropped"
    );
    assert_eq!(card[1]["x"], json!(10_000_000), "places are clamped");
    assert_eq!(card[1]["width"], json!(1));
    assert_eq!(
        card[1]["losos"]["device"]["type"],
        json!("__proto__"),
        "LosOS keys stay data"
    );
    let arrow_id = page.edges();
    assert_eq!(arrow_id.len(), 2);
    assert!(arrow_id[0].get("fromSide").is_none());
    assert!(arrow_id[1].get("toEnd").is_none());
    let many: Vec<Value> = (0..10_000)
        .map(|i| json!({ "id": format!("n{i}"), "type": "text", "x": i, "y": 0, "width": 10, "height": 10, "text": "" }))
        .collect();
    assert_eq!(
        page.open(&json!({ "nodes": many }), "big.canvas")["skipped"],
        json!(5000)
    );
    assert_eq!(page.nodes().len(), 5000, "the cap holds");
    assert_eq!(page.node("n0")["x"], json!(0));
    let huge = "x".repeat(9 << 20);
    assert_eq!(
        Page::read(&page.core_mut().open(&huge, "x"))["error"],
        json!("tooBig")
    );
}

#[test]
fn the_last_diagram_is_kept_only_after_a_change() {
    let mut page = Page::new();
    assert!(page.core_mut().take_last().is_none());
    page.text_card(0, 0, "hello");
    let kept = page.core_mut().take_last().unwrap_or_default();
    assert!(kept.contains("hello"));
    assert!(
        page.core_mut().take_last().is_none(),
        "nothing changed since"
    );
    assert_eq!(
        Page::read(&page.core_mut().rename("Launch plan"))["name"],
        json!("Launch plan")
    );
    let kept = page.core_mut().take_last().unwrap_or_default();
    assert_eq!(
        Page::read(&page.core().peek(&kept)),
        json!({ "name": "Launch plan" })
    );
    assert_eq!(
        Page::read(&page.core_mut().rename("  "))["error"],
        json!("needsName")
    );
    assert_eq!(
        Page::read(&page.core_mut().rename(&"x".repeat(61)))["error"],
        json!("nameTooLong")
    );
}

#[test]
fn a_shared_text_reads_back_and_its_commas_are_mended() {
    let mut page = Page::new();
    let one = page.text_card(0, 0, "one");
    let two = page.text_card(400, 0, "two");
    page.arrow(&one, &two);
    let text = Page::read(&page.core().export())["text"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let mut other = Page::new();
    assert_eq!(
        Page::read(&other.core_mut().sync(&text)),
        json!({ "skipped": 0 })
    );
    assert_eq!(other.file()["nodes"], page.file()["nodes"]);
    // Two people's merged edits lost one comma between two cards.
    let broken = text.replacen("},\n    {", "}\n    {", 1);
    assert_ne!(broken, text);
    assert_eq!(
        Page::read(&other.core_mut().sync(&broken)),
        json!({ "skipped": 0 })
    );
    assert_eq!(
        Page::read(&other.core_mut().undo())["error"],
        json!("nothingToUndo"),
        "undo is the room's"
    );
}

#[test]
fn a_packed_file_names_the_diagram_without_its_extension() {
    let mut page = Page::new();
    page.open(&json!({ "nodes": [] }), "Week.canvasx");
    assert_eq!(Page::read(&page.core().export())["name"], json!("Week"));
}
