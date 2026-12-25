use super::Page;
use alloc::string::String;
use serde_json::{json, Value};

fn html(properties: &Value) -> String {
    Page {
        properties: Some(properties),
        body: "<p>Hi</p>",
        stem: "Plan",
        css: "p{}",
    }
    .html(&mut |_| None)
}

#[test]
fn the_page_follows_the_front_matter() {
    let page = html(&json!({"page": {
        "size": "A5", "orientation": "landscape", "margin": "narrow"
    }}));
    assert!(
        page.contains("p{}\n@page { size: 210mm 148mm; margin: 12.7mm; }"),
        "{page}"
    );
    assert!(page.contains("<title>Plan</title>"), "{page}");
    assert!(page.contains("<body><p>Hi</p></body>"), "{page}");
}

#[test]
fn the_language_and_title_are_escaped() {
    let page = html(&json!({"lang": "sk", "title": "Práca <1>"}));
    assert!(page.contains("<html lang=\"sk\">"), "{page}");
    assert!(page.contains("<title>Práca &lt;1&gt;</title>"), "{page}");
    assert!(page.contains("@page { size: 210mm 297mm; margin: 25.4mm; }"));
}
