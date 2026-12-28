use std::string::String;
use std::vec;

use serde_json::{json, Value};

use crate::profiles::{Document, Page, PageChange, Showcase};

fn checked(body: &Value) -> Result<PageChange, String> {
    PageChange::parse(body)?.checked()
}

#[test]
fn a_page_changes_one_part_at_a_time() {
    let mut doc = Document::default();
    let written = json!({ "accolades": [
        { "emblem": "🥇", "title": " Longest rebuild watched ", "note": "Four hours." },
        { "emblem": "🦆", "title": "Rubber duck of the year" },
    ]});
    doc.change_page("eva", checked(&written).unwrap());
    let words = json!({
        "accolades": null,
        "words": { "title": "About the garden", "body": "Beans.\r\nMore beans." },
        "showcases": ["words", "accolades"],
    });
    let page = doc.change_page("eva", checked(&words).unwrap()).into_page();
    assert_eq!(page.accolades().len(), 2);
    assert_eq!(*page.accolades()[0].title(), "Longest rebuild watched");
    assert_eq!(*page.words().body(), "Beans.\nMore beans.");
    assert_eq!(*page.showcases(), [Showcase::Words, Showcase::Accolades]);
    // Someone who wrote nothing has every part on, in the usual order.
    assert_eq!(*doc.profile("oma").page(), Page::default());
}

#[test]
fn a_page_says_what_it_will_not_take() {
    let refused = |body: Value| checked(&body).unwrap_err();
    let medal =
        |emblem: &str, title: &str| json!({ "accolades": [{ "emblem": emblem, "title": title }] });
    assert!(refused(medal("", "Won")).contains("one emoji"));
    assert!(refused(medal("gold", "Won")).contains("one emoji"));
    assert!(refused(medal("🥇", "  ")).contains("say what"));
    assert!(refused(medal("🥇", &"x".repeat(61))).contains("60 characters"));
    let many = vec![json!({ "emblem": "🥇", "title": "Won" }); 25];
    assert!(refused(json!({ "accolades": many })).contains("24 accolades"));
    assert!(refused(json!({ "showcases": ["words", "words"] })).contains("once"));
    assert!(refused(json!({ "showcases": ["steam"] })).contains("body must be JSON"));
    assert!(refused(json!({ "words": { "body": "x".repeat(2001) } })).contains("2000"));
}

#[test]
fn a_page_taken_down_loses_its_words() {
    let mut doc = Document::default();
    let body = json!({ "accolades": [{ "emblem": "💩", "title": "Rude" }], "words": { "body": "Rude too" } });
    doc.change_page("eva", checked(&body).unwrap());
    assert_eq!(*doc.clear_page("eva").unwrap().page(), Page::default());
    assert_eq!(*doc.profile("eva").page(), Page::default());
    assert!(doc.clear_page("oma").is_none());
}
