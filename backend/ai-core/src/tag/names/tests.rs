use super::*;

#[test]
fn matrix_localpart_keeps_the_tag_prefix() {
    for assistant in ["losos-tag", "tag-losos-tag"] {
        assert_eq!(TagName::matrix_localpart(assistant), "tag-losos-tag");
    }
}

#[test]
fn a_name_ends_at_the_first_colon() {
    let user = MatrixUser("@tag-gardener:box.local:8448");
    assert_eq!(user.localpart(), Some("tag-gardener"));
    assert_eq!(MatrixUser("tag-gardener:box").localpart(), None);
    assert!(MatrixUser("@tag-gardener").is_assistant());
    assert!(!MatrixUser("@eva:box.local").is_assistant());
}
