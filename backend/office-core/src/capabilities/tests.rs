use super::*;

#[test]
fn native_formats_are_editable() {
    let types = Capabilities::native();
    for ext in [
        "md", "paper", "slides", "tmplt", "paperx", "slidesx", "tmpltx",
    ] {
        let kind = types.action(ext).unwrap();
        assert_eq!(kind.mode, OfficeMode::Native);
        assert!(kind.edit);
    }
}

#[test]
fn legacy_formats_are_importable() {
    let types = Capabilities::native();
    let docx = types.action("docx").unwrap();
    assert_eq!(docx.mode, OfficeMode::Import);
    assert!(!docx.edit);
    assert_eq!(docx.import_target, Some("paper"));
}

#[test]
fn pdf_is_view_only() {
    let types = Capabilities::native();
    assert_eq!(types.action("PDF").unwrap().mode, OfficeMode::View);
}
