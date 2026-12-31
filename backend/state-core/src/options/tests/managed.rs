//! Which changes belong to the gateway a box joined.

use super::*;
use alloc::{format, string::ToString};

fn doc() -> OptionsDoc {
    let option = |name: &str, default: Value, managed: bool| {
        json!({ "name": name, "group": "x", "editor": { "kind": "str" }, "nixType": "x",
            "default": default, "managed": managed })
    };
    let options = [
        option("chat.enable", json!(true), true),
        option("repos.site.name", json!("Repos"), true),
        option("upgradeFlakeUri", json!("x"), false),
    ];
    serde_json::from_value(json!({ "version": 1, "options": options })).unwrap()
}

fn changed(before: &str, after: &str) -> Vec<String> {
    let body = |lines: &str| format!("{{ ... }}:\n{{\n{lines}\n}}\n");
    doc().managed_changes(&body(before), &body(after))
}

#[test]
fn only_a_managed_value_that_moved_is_the_gateways() {
    let off = "  losos.chat.enable = false;";
    assert_eq!(changed("", off), ["chat.enable"]);
    assert_eq!(changed(off, ""), ["chat.enable"]);
    assert_eq!(changed(off, off), [] as [&str; 0]);
    assert_eq!(
        changed("", "  losos.upgradeFlakeUri = \"y\";"),
        [] as [&str; 0]
    );
}

#[test]
fn the_default_written_out_is_no_change() {
    assert_eq!(changed("", "  losos.chat.enable = true;"), [] as [&str; 0]);
    assert_eq!(
        changed("  losos.repos.site.name = \"Repos\";", ""),
        [] as [&str; 0]
    );
}

#[test]
fn a_document_as_graphql_answers_it_is_read() {
    let options = json!([{ "name": "chat.enable", "group": "chat", "editor": { "kind": "bool" },
        "nixType": "boolean", "default": true, "managed": null, "perBox": null, "ownerOnly": null }]);
    let doc = json!({ "version": 1, "options": options }).to_string();
    assert!(!OptionsDoc::parse(&doc).unwrap().options()[0].managed());
}
