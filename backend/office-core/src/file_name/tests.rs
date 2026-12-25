use super::FileName;

#[test]
fn names() {
    assert!(FileName::valid("Report (final).docx"));
    assert!(FileName::valid("Zpráva.odt"));
    for bad in [
        "",
        ".x",
        "a/b",
        "a\\b",
        "a\nb",
        " a",
        "a ",
        &"x".repeat(256),
    ] {
        assert!(!FileName::valid(bad), "{bad:?}");
    }
}

#[test]
fn only_templates_are_served() {
    assert!(FileName::is_template("Letter.tmplt"));
    assert!(FileName::is_template("Thesis.TMPLTX"));
    assert!(!FileName::is_template("Notes.paper"));
    assert!(!FileName::is_template("Deck.slidesx"));
    assert!(!FileName::is_template("secret.tmplt.txt"));
}

#[test]
fn an_extension_reads_as_the_standard_library_reads_it() {
    for path in [
        "",
        ".",
        "..",
        "/",
        "a",
        "a.xml",
        ".xml",
        "a.",
        "a.b.xml",
        "x/a.xml",
        "x/.xml",
        "x/a.xml/",
        "x/a.xml/.",
        "x/a.xml//",
        "x/..",
        "x.y/a",
        "./a.xml",
        "..xml",
        "...",
        "a/./b.XML",
    ] {
        let std_reads = std::path::Path::new(path)
            .extension()
            .and_then(|ext| ext.to_str());
        assert_eq!(FileName::path_extension(path), std_reads, "{path:?}");
    }
}
