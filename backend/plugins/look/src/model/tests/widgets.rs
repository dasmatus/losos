use super::*;
use alloc::{format, string::ToString, vec, vec::Vec};

#[test]
fn widgets_are_minted_with_ids_that_are_never_reused() {
    let mut l = Mem::default();
    let first = cmd_put_widget(&mut l, &draft("Clock", "<b>12:00</b>")).unwrap();
    assert_eq!(first["widget"]["id"], "w1");
    assert_eq!(first["widget"]["name"], "Clock");
    assert_eq!(first["widget"]["span"], "half");
    let second = cmd_put_widget(&mut l, &draft("Weather", "<i>sun</i>")).unwrap();
    assert_eq!(second["widget"]["id"], "w2");

    assert_eq!(cmd_delete_widget(&mut l, "w1").unwrap()["deleted"], true);
    assert_eq!(cmd_delete_widget(&mut l, "w1").unwrap()["deleted"], false);

    let third = cmd_put_widget(&mut l, &draft("Clock again", "<b>1</b>")).unwrap();
    assert_eq!(third["widget"]["id"], "w3", "w1 must not come back");

    let doc = cmd_look(&mut l, &person("ada")).unwrap();
    let ids: Vec<&str> = doc["widgets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["w2", "w3"]);
}

#[test]
fn a_widget_is_edited_in_place() {
    let mut l = Mem::default();
    cmd_put_widget(&mut l, &draft("Clock", "<b>12:00</b>")).unwrap();
    let edit = WidgetDraft {
        id: Some("w1".to_string()),
        name: "  Big clock  ".to_string(),
        span: Span::Full,
        files: vec![
            file(
                "index.html",
                "<b>13:00</b><link rel=stylesheet href=clock.css>",
            ),
            file("clock.css", "b { color: red }"),
        ],
    };
    let doc = cmd_put_widget(&mut l, &edit).unwrap();
    assert_eq!(doc["widget"]["id"], "w1");
    assert_eq!(doc["widget"]["name"], "Big clock", "names are trimmed");
    assert_eq!(doc["widget"]["span"], "full");
    assert_eq!(l.look.widgets.len(), 1);
    assert_eq!(l.look.widgets[0].files.len(), 2);
    assert_eq!(*l.look.widgets[0].files[1].name(), "clock.css");

    let missing = WidgetDraft {
        id: Some("w9".to_string()),
        ..edit
    };
    let err = cmd_put_widget(&mut l, &missing).unwrap_err();
    assert!(err.downcast_ref::<Invalid>().is_some(), "{err}");
}

#[test]
fn the_sizes_are_enforced() {
    let mut l = Mem::default();
    let cases = [
        draft("", "<b/>"),
        draft("   ", "<b/>"),
        draft(&"n".repeat(MAX_NAME_CHARS + 1), "<b/>"),
        draft("tab\there", "<b/>"),
        draft("Empty", "   "),
        draft("Huge", &"x".repeat(MAX_WIDGET_BYTES + 1)),
        WidgetDraft {
            id: Some("../w1".to_string()),
            ..draft("Bad id", "<b/>")
        },
    ];
    for case in &cases {
        let err = cmd_put_widget(&mut l, case).unwrap_err();
        assert!(err.downcast_ref::<Invalid>().is_some(), "{case:?}: {err}");
    }
    assert_eq!(l.look.widgets, [] as [crate::model::HandWidget; 0]);

    // Exactly at the limits is fine.
    let edge = draft(&"n".repeat(MAX_NAME_CHARS), &"x".repeat(MAX_WIDGET_BYTES));
    cmd_put_widget(&mut l, &edge).unwrap();

    for i in 1..MAX_WIDGETS {
        cmd_put_widget(&mut l, &draft(&format!("w{i}"), "<b/>")).unwrap();
    }
    let err = cmd_put_widget(&mut l, &draft("one too many", "<b/>")).unwrap_err();
    assert!(err.downcast_ref::<Invalid>().is_some(), "{err}");
    assert_eq!(l.look.widgets.len(), MAX_WIDGETS);
}

#[test]
fn a_widget_saved_with_one_source_reads_as_its_index() {
    let look: Look = serde_json::from_str(
        r#"{"widgets":[{"id":"w1","name":"Old","span":"half","source":"<b>1</b>"}]}"#,
    )
    .unwrap();
    assert_eq!(look.widgets[0].files, vec![WidgetFile::entry("<b>1</b>")]);
    // And it is written back with files, not source.
    let written = serde_json::to_value(&look.widgets[0]).unwrap();
    assert!(written.get("source").is_none());
    assert_eq!(written["files"][0]["name"], "index.html");
}

#[test]
fn drafts_are_read_strictly() {
    let doc = json!({ "name": "Clock", "source": "<b/>", "span": "full" });
    let parsed = parse_draft(&doc).unwrap();
    assert_eq!(parsed.span, Span::Full);
    assert_eq!(parsed.id, None);
    assert_eq!(parsed.files, vec![WidgetFile::entry("<b/>")]);
    let doc = json!({ "name": "Clock", "files": [
        { "name": "index.html", "content": "<b/>" },
        { "name": "a.css", "content": "" },
    ] });
    assert_eq!(parse_draft(&doc).unwrap().files.len(), 2);
    assert!(parse_draft(&json!({ "name": "x", "files": "<b/>" })).is_none());
    assert!(parse_draft(&json!({ "name": "x", "files": [{ "name": "index.html" }] })).is_none());
    let doc = json!({ "id": "w4", "name": "Clock", "files": null, "source": "<b/>" });
    assert_eq!(parse_draft(&doc).unwrap().span, Span::Half);
    assert_eq!(parse_draft(&doc).unwrap().id.as_deref(), Some("w4"));
    assert!(parse_draft(&json!({ "name": "Clock" })).is_none());
    assert!(parse_draft(&json!({ "name": 1, "source": "<b/>" })).is_none());
    assert!(parse_draft(&json!({ "name": "x", "source": "<b/>", "span": "wide" })).is_none());
    assert!(parse_draft(&json!({ "id": 7, "name": "x", "source": "<b/>" })).is_none());
}

#[test]
fn an_older_or_damaged_document_still_opens() {
    let look: Look = serde_json::from_str(r#"{"version":1}"#).unwrap();
    assert_eq!(look, Look::default());
    let look: Look =
        serde_json::from_str(r#"{"background":{"kind":"shipped","name":"grid"},"extra":true}"#)
            .unwrap();
    assert_eq!(
        look.background,
        Background::Shipped {
            name: "grid".to_string()
        }
    );
    assert_eq!(look.veil, DEFAULT_VEIL);
}
