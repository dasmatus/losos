use super::*;

fn draw(html: &str) -> String {
    splice(html, |name, props| {
        Html::trusted(format!(
            "[{name}{}]",
            if props.is_empty() {
                String::new()
            } else {
                format!(" {}", Value::Object(props.clone()))
            }
        ))
    })
    .into_string()
}

#[test]
fn placeholders_become_blocks_and_the_text_stays() {
    let html = concat!(
        "<div class=\"mdx-document mdx-page-text\"><h1>Hi</h1></div>\n",
        "<losos-block data-block=\"BoxName\" data-props=\"{}\"></losos-block>\n",
        "<losos-block data-block=\"Apps\" data-props=\"{&quot;hideStorage&quot;:true}\"></losos-block>",
    );
    assert_eq!(
        draw(html),
        "<div class=\"mdx-document mdx-page-text\"><h1>Hi</h1></div>\n[BoxName]\n[Apps {\"hideStorage\":true}]"
    );
}

#[test]
fn a_block_with_children_and_nested_blocks_is_one_block() {
    let html = "<losos-block data-block=\"A\" data-props=\"{}\"><p>x</p><losos-block data-block=\"B\" data-props=\"{}\"></losos-block></losos-block>after";
    assert_eq!(draw(html), "[A]after");
}

#[test]
fn buttons_get_the_pages_classes() {
    let html =
        "<p><a href=\"/apps\" class=\"mdx-button mdx-button-secondary mdx-button-sm\">Apps</a></p>";
    let out = draw(html);
    assert!(
        out.contains(&ui::button_classes(Variant::Secondary, Size::Sm)),
        "{out}"
    );
    assert!(out.contains("href=\"/apps\""));
    assert!(!out.contains("mdx-button-secondary"));
}

#[test]
fn a_page_nobody_changed_is_not_there() {
    let answer = serde_json::json!({ "pages": { "overview": { "html": "x" } }, "style": "3" });
    assert_eq!(changed(Some(&answer), "overview").as_deref(), Some("x"));
    assert_eq!(changed(Some(&answer), "settings.storage"), None);
    assert_eq!(changed(None, "overview"), None);
    assert_eq!(
        style_href(Some(&answer)).as_deref(),
        Some("/api/pages/style.css?v=3")
    );
    assert_eq!(
        style_href(Some(&serde_json::json!({ "pages": {}, "style": null }))),
        None
    );
}
