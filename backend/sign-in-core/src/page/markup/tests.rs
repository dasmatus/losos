use super::{Notice, Page};
use alloc::string::String;

#[test]
fn escapes_what_a_visitor_typed() {
    let page = Page {
        host: "box.local".into(),
        target: Some("/x?a=1&b=\"2\"".into()),
        name: "<script>alert(1)</script>".into(),
        notice: Some(Notice::Refused),
        proof: String::new(),
    }
    .render();
    assert!(!page.contains("<script>"));
    assert!(page.contains("&lt;script&gt;"));
    assert!(page.contains("value=\"/x?a=1&amp;b=&quot;2&quot;\""));
    assert!(page.contains("role=\"alert\""));
}

#[test]
fn has_no_inline_script_and_no_inline_style() {
    let page = Page::default().render();
    assert!(!page.contains("<script>"));
    assert_eq!(page.matches("<script").count(), 2);
    assert!(page.contains("<script src=\"/auth/passkey.js\" defer>"));
    assert!(page.contains("<script src=\"/auth/field.js\" defer>"));
    assert!(!page.contains("style="));
    assert!(!page.contains("<style"));
    assert!(!page.contains("Create an account"));
}
