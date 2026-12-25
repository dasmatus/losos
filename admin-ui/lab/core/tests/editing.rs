//! Editing: cards, arrows, undo, groups, alignment, paste and templates.

mod support;

use serde_json::json;
use support::Page;

#[test]
fn cards_and_arrows_take_their_fields_and_refuse_bad_ones() {
    let mut page = Page::new();
    let one = page.text_card(0, 0, "a");
    let two = page.text_card(400, 0, "b");
    let arrow_id = page.arrow(&one, &two);
    let patch = json!({ "color": "3", "styleAttributes": { "shape": "pill" }, "width": 300 });
    assert!(
        Page::read(&page.core_mut().update_card(&one, &patch.to_string()))
            .get("error")
            .is_none()
    );
    let card = page.node(&one);
    assert_eq!(
        (card["color"].clone(), card["width"].clone()),
        (json!("3"), json!(300))
    );
    assert_eq!(card["styleAttributes"]["shape"], json!("pill"));
    let refusals = [
        (json!({ "color": "red" }), "notAColor"),
        (
            json!({ "styleAttributes": { "shape": "star" } }),
            "noSuchStyle",
        ),
        (json!({ "width": "wide" }), "needsSize"),
    ];
    for (patch, code) in refusals {
        assert_eq!(
            Page::read(&page.core_mut().update_card(&one, &patch.to_string()))["error"],
            json!(code)
        );
    }
    let arrow =
        json!({ "label": "next", "styleAttributes": { "path": "dotted" }, "toEnd": "none" });
    assert!(
        Page::read(&page.core_mut().update_arrow(&arrow_id, &arrow.to_string()))
            .get("error")
            .is_none()
    );
    assert_eq!(page.edges()[0]["label"], json!("next"));
    assert_eq!(
        Page::read(
            &page
                .core_mut()
                .update_arrow(&arrow_id, &json!({ "toNode": one }).to_string())
        )["error"],
        json!("sameCard")
    );
    let link = json!({ "type": "link", "x": 0, "y": 0 });
    assert_eq!(
        Page::read(&page.core_mut().add_card(&link.to_string()))["error"],
        json!("linkNeedsAddress")
    );
    // Deleting one card takes its arrows with it.
    let gone = Page::read(
        &page
            .core_mut()
            .delete(&json!({ "nodes": [two] }).to_string()),
    );
    assert_eq!(gone["nodes"], json!([two]));
    assert_eq!(page.edges(), [] as [serde_json::Value; 0]);
    let mut copy = Page::new();
    copy.open(&page.file(), "copy.canvas");
    assert_eq!(copy.file()["nodes"], page.file()["nodes"]);
}

#[test]
fn a_drag_is_one_undo_step() {
    let mut page = Page::new();
    let one = page.text_card(0, 0, "a");
    for _ in 0..5 {
        page.core_mut()
            .move_cards(&json!([one]).to_string(), 10.0, 5.0, 7.0);
    }
    assert_eq!(page.node(&one)["x"], json!(50));
    page.core_mut().undo();
    assert_eq!(
        page.node(&one)["x"],
        json!(0),
        "the whole drag goes back at once"
    );
    page.core_mut().redo();
    assert_eq!(page.node(&one)["y"], json!(25));
    let rect = json!({ "x": -10, "y": -10, "width": 5, "height": 400 });
    page.core_mut().resize(&one, &rect.to_string(), 8.0);
    assert_eq!(
        page.node(&one)["width"],
        json!(20),
        "a card is never smaller than 20"
    );
}

#[test]
fn groups_carry_what_lies_inside_and_ungroup_keeps_it() {
    let mut page = Page::new();
    let one = page.text_card(0, 0, "a");
    let two = page.text_card(0, 200, "b");
    let outside = page.text_card(900, 0, "c");
    let group_id = Page::read(
        &page
            .core_mut()
            .group(&json!([one, two]).to_string(), "Team"),
    )["node"]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert_eq!(
        page.nodes()[0]["id"],
        json!(group_id),
        "a group goes under everything"
    );
    let moved = Page::read(&page.core_mut().move_cards(
        &json!([group_id]).to_string(),
        100.0,
        0.0,
        1.0,
    ));
    assert_eq!(moved["moved"].as_array().map(Vec::len), Some(3));
    assert_eq!(page.node(&outside)["x"], json!(900));
    let un = Page::read(&page.core_mut().ungroup(&json!([group_id]).to_string()));
    assert_eq!(un["nodes"].as_array().map(Vec::len), Some(2));
    assert_eq!(page.nodes().len(), 3);
}

#[test]
fn align_and_spread() {
    let mut page = Page::new();
    let ids: Vec<String> = [(0, 0), (100, 50), (700, 20)]
        .iter()
        .map(|(x, y)| page.text_card(*x, *y, ""))
        .collect();
    page.core_mut().align(&json!(ids).to_string(), "top");
    assert!(ids.iter().all(|id| page.node(id)["y"] == json!(0)));
    page.core_mut().align(&json!(ids).to_string(), "horizontal");
    // 950 wide in all, three 250-wide cards: gaps of 100.
    assert_eq!(page.node(&ids[1])["x"], json!(350));
    assert_eq!(
        Page::read(&page.core_mut().align(&json!([ids[0]]).to_string(), "left"))["error"],
        json!("pickTwo")
    );
    assert_eq!(
        Page::read(&page.core_mut().align(&json!(ids).to_string(), "diagonal"))["error"],
        json!("noSuchAlignment")
    );
}

#[test]
fn copy_paste_and_templates_get_fresh_ids() {
    let mut page = Page::new();
    let one = page.text_card(0, 0, "a");
    let two = page.text_card(400, 0, "b");
    page.arrow(&one, &two);
    let text = Page::read(&page.core().copy(&json!([one, two]).to_string()))["text"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let pasted = Page::read(&page.core_mut().paste(&text, 1000.0, 1000.0));
    assert_eq!(pasted["nodes"].as_array().map(Vec::len), Some(2));
    assert_eq!(pasted["edges"].as_array().map(Vec::len), Some(1));
    let first = pasted["nodes"][0].as_str().unwrap_or("").to_string();
    assert_ne!(first, one);
    assert_eq!(page.node(&first)["x"], json!(1000));
    assert_eq!(first.len(), 16, "ids are Obsidian's sixteen hex digits");
    for lang in ["en", "sk", "de"] {
        let mut other = Page::new();
        let r = Page::read(&other.core_mut().insert_template("network", lang, 0.0, 0.0));
        assert!(r.get("error").is_none(), "{r}");
        let devices = other
            .nodes()
            .iter()
            .filter(|card| card["losos"]["device"]["type"].is_string())
            .count();
        assert_eq!(devices, 4, "{lang}");
    }
    assert_eq!(
        Page::read(&page.core_mut().insert_template("nope", "en", 0.0, 0.0))["error"],
        json!("noSuchTemplate")
    );
    assert_eq!(
        Page::read(&page.core_mut().paste("{}", 0.0, 0.0))["error"],
        json!("nothingToPaste")
    );
    assert!(
        Page::read(&page.core_mut().undo()).get("error").is_none(),
        "the refused paste left the history alone"
    );
}
