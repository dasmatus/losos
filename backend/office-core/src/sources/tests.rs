use super::PictureSources;
use alloc::collections::BTreeMap;
use alloc::string::ToString;
use alloc::vec;

#[test]
fn collect_pictures_finds_plain_relative_src_values() {
    let doc = concat!(
        "<img src=\"tent.png\"/> text src=\"images/camp.jpg\" ",
        "<img src=\"tent.png\"/>"
    );
    assert_eq!(
        PictureSources::collect(doc),
        vec!["tent.png".to_string(), "images/camp.jpg".to_string()]
    );
}

#[test]
fn collect_pictures_skips_absolute_url_and_dotdot() {
    let doc = concat!(
        "<img src=\"/etc/passwd\"/>",
        "<img src=\"//evil.example/x.png\"/>",
        "<img src=\"https://example.com/x.png\"/>",
        "<img src=\"http://example.com/x.png\"/>",
        "<img src=\"data:image/png;base64,AAAA\"/>",
        "<img src=\"C:\\\\x.png\"/>",
        "<img src=\"../secret.png\"/>",
        "<img src=\"a/../../secret.png\"/>",
        "<img src=\"..\"/>",
        "<img src=\"\"/>",
        "<img src=\"keep.png\"/>"
    );
    assert_eq!(PictureSources::collect(doc), vec!["keep.png".to_string()]);
}

#[test]
fn rewrite_sources_is_a_single_pass() {
    let mut map = BTreeMap::new();
    map.insert("images/tent.png".to_string(), "tent.png".to_string());
    map.insert("tent.png".to_string(), "renamed.png".to_string());
    // A key that would match a rewritten value is not applied again.
    map.insert("a.png".to_string(), "src=\"b.png\"".to_string());
    map.insert("b.png".to_string(), "c.png".to_string());
    let doc = concat!(
        "<img src=\"images/tent.png\"/>",
        "<img src=\"tent.png\"/>",
        "<img src=\"a.png\"/>",
        "<img src=\"missing.png\"/>"
    );
    assert_eq!(
        PictureSources::rewrite(doc, &map),
        concat!(
            "<img src=\"tent.png\"/>",
            "<img src=\"renamed.png\"/>",
            "<img src=\"src=\"b.png\"\"/>",
            "<img src=\"missing.png\"/>"
        )
    );
}

#[test]
fn rewrite_sources_leaves_everything_else_alone() {
    let map = BTreeMap::from([("x.png".to_string(), "y.png".to_string())]);
    let doc = "no sources here; src=\"x.png\" unquoted; src=\"x.png";
    // Only a complete `src="..."` attribute is rewritten; an unterminated
    // one at the end is left as it is.
    assert_eq!(
        PictureSources::rewrite(doc, &map),
        "no sources here; src=\"y.png\" unquoted; src=\"x.png"
    );
    assert_eq!(
        PictureSources::rewrite("src=\"x.png\"", &map),
        "src=\"y.png\""
    );
}
