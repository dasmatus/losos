use super::*;

#[test]
fn a_huge_upload_is_refused_before_it_is_read() {
    let temp = NamedTempFile::new().unwrap();
    // A sparse terabyte: reading it whole would take that much memory.
    temp.as_file().set_len(1 << 40).unwrap();
    let refused = Packing::document(Kind::Paper, temp.path()).unwrap_err();
    assert!(matches!(refused, Packing::TooLarge), "{refused:?}");
    assert_eq!(refused.answer().status(), StatusCode::PAYLOAD_TOO_LARGE);
}

#[test]
fn a_document_that_fits_is_read_whole() {
    let temp = NamedTempFile::new().unwrap();
    std::fs::write(temp.path(), "# Káva\n").unwrap();
    assert_eq!(
        Packing::document(Kind::Paper, temp.path()).unwrap(),
        "# Káva\n"
    );
    std::fs::write(temp.path(), [0xff, 0xfe]).unwrap();
    let refused = Packing::document(Kind::Paper, temp.path()).unwrap_err();
    assert!(matches!(refused, Packing::NotText), "{refused:?}");
}
