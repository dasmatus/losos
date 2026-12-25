use super::GraphText;

#[test]
fn a_field_has_its_whole_operation() {
    assert!(GraphText::operations().get("tagView").is_some());
}
