use super::*;

#[test]
fn collect_pictures_finds_plain_relative_src_values() {
    let doc = concat!(
        "<img src=\"tent.png\"/> text src=\"images/camp.jpg\" ",
        "<img src=\"tent.png\"/>"
    );
    assert_eq!(
        collect_pictures(doc),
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
    assert_eq!(collect_pictures(doc), vec!["keep.png".to_string()]);
}

fn xz_available() -> bool {
    std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_ok()
}

#[test]
fn pack_plain_collapses_nested_paths_and_rewrites_the_document() {
    if !xz_available() {
        return;
    }
    let doc = concat!(
        "# Trip\n\n",
        "<img src=\"images/tent.png\"/>\n",
        "<img src=\"photos/camp.jpg\"/>\n"
    );
    let mut asked = Vec::new();
    let bytes = pack_plain(Kind::Paper, "Trip", doc, &mut |value| {
        asked.push(value.to_string());
        Some(vec![u8::try_from(value.len()).unwrap_or(u8::MAX); 4])
    })
    .unwrap();
    assert!(asked.contains(&"images/tent.png".to_string()));
    assert!(asked.contains(&"photos/camp.jpg".to_string()));
    let pkg = unpack(&bytes).unwrap();
    // Nested `images/tent.png` collapses to `tent.png`.
    assert_eq!(pkg.media.len(), 2);
    assert!(pkg.media.iter().any(|(n, _)| n == "tent.png"), "{pkg:?}");
    assert!(pkg.media.iter().any(|(n, _)| n == "camp.jpg"), "{pkg:?}");
    // The document is rewritten to the archive names.
    assert!(
        pkg.document.contains("src=\"tent.png\""),
        "{}",
        pkg.document
    );
    assert!(
        pkg.document.contains("src=\"camp.jpg\""),
        "{}",
        pkg.document
    );
    assert!(!pkg.document.contains("images/"), "{}", pkg.document);
    assert!(!pkg.document.contains("photos/"), "{}", pkg.document);
}

#[test]
fn pack_plain_leaves_a_missing_picture_as_is() {
    if !xz_available() {
        return;
    }
    let doc = "<img src=\"here.png\"/><img src=\"gone.png\"/>";
    let bytes = pack_plain(Kind::Paper, "Doc", doc, &mut |value| {
        (value == "here.png").then(|| vec![1, 2, 3])
    })
    .unwrap();
    let pkg = unpack(&bytes).unwrap();
    assert_eq!(pkg.media, vec![("here.png".to_string(), vec![1, 2, 3])]);
    // The missing picture is left as is.
    assert!(
        pkg.document.contains("src=\"gone.png\""),
        "{}",
        pkg.document
    );
    assert!(
        pkg.document.contains("src=\"here.png\""),
        "{}",
        pkg.document
    );
}

#[test]
fn pack_plain_numbers_two_sources_sharing_a_last_component() {
    if !xz_available() {
        return;
    }
    let doc = concat!("<img src=\"a/x.png\"/>\n", "<img src=\"b/x.png\"/>");
    let bytes = pack_plain(Kind::Slides, "Deck", doc, &mut |value| {
        Some(if value == "a/x.png" { vec![1] } else { vec![2] })
    })
    .unwrap();
    let pkg = unpack(&bytes).unwrap();
    // `a/x.png` and `b/x.png` become `x.png` and `x (2).png`.
    assert_eq!(
        pkg.media,
        vec![
            ("x (2).png".to_string(), vec![2]),
            ("x.png".to_string(), vec![1]),
        ]
    );
    assert!(pkg.document.contains("src=\"x.png\""), "{}", pkg.document);
    assert!(
        pkg.document.contains("src=\"x (2).png\""),
        "{}",
        pkg.document
    );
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
        rewrite_sources(doc, &map),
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
        rewrite_sources(doc, &map),
        "no sources here; src=\"y.png\" unquoted; src=\"x.png"
    );
    assert_eq!(rewrite_sources("src=\"x.png\"", &map), "src=\"y.png\"");
}
