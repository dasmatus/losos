use super::Attached;

#[test]
fn an_id_never_leaves_its_folder_and_a_name_never_its_header() {
    assert!(Attached::is_id("0a1b-2C"));
    assert!(!Attached::is_id(""));
    assert!(!Attached::is_id("../state"));
    assert_eq!(
        Attached::disposition("a\"b\\c\r\nd.png"),
        "attachment; filename=\"a_b_c__d.png\""
    );
}
