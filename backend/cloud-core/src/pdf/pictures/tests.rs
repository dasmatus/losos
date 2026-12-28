use super::Pictures;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

fn inline(html: &str, read: &mut dyn FnMut(&str) -> Option<Vec<u8>>) -> String {
    Pictures { read, used: 0 }.inline(html)
}

#[test]
fn a_picture_beside_the_document_goes_inside() {
    let html = "<p><img src=\"tent%20a.png\" alt=\"Tent\"></p>";
    let out = inline(html, &mut |name| {
        (name == "tent a.png").then(|| b"PNG".to_vec())
    });
    assert_eq!(
        out,
        "<p><img src=\"data:image/png;base64,UE5H\" alt=\"Tent\"></p>"
    );
}

#[test]
fn a_picture_from_elsewhere_is_left_out() {
    let mut asked = Vec::new();
    let mut read = |name: &str| {
        asked.push(name.to_string());
        Some(b"x".to_vec())
    };
    let out = inline(
        "<img src=\"https://x.example/a.png\"><img src=\"../b.png\"><img src=\"c.exe\">",
        &mut read,
    );
    assert_eq!(out, "<img src=\"\"><img src=\"\"><img src=\"\">");
    assert!(asked.is_empty(), "{asked:?}");
}
