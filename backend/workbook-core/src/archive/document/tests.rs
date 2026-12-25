use super::MdxDocument;

#[test]
fn cells_come_back_as_written() {
    let mut document = MdxDocument::new();
    document.add("s1", "c0", 2, "# Hi\n~~~").unwrap();
    document.add("s1", "c1", 3, "x").unwrap();
    assert!(document.add("s1", "c1", 4, "a\n~~~~").is_err());
    let cells = MdxDocument::cells(document.text(), |id| id == "s1").unwrap();
    assert_eq!(
        cells,
        [
            ("s1".into(), "c0".into(), 2, "# Hi\n~~~\n".into()),
            ("s1".into(), "c1".into(), 3, "x\n".into()),
        ]
    );
    assert!(MdxDocument::cells(document.text(), |_| false).is_err());
}

#[test]
fn a_broken_fence_is_refused() {
    for source in ["~~~~mdx", "## s/c0/1", "~~~~", "## s/x/1", "## s/c0/x"] {
        assert!(MdxDocument::cells(source, |_| true).is_err(), "{source}");
    }
}

#[test]
fn script_left_after_rendering_is_refused() {
    assert!(MdxDocument::check_rendered("<p>fine</p>").is_ok());
    assert!(MdxDocument::check_rendered("<IFrame src=x>").is_err());
}
