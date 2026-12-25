use super::SpareKey;

#[test]
fn a_key_opens_only_with_itself() {
    let key = SpareKey::read("0123abcd\n").unwrap();
    assert_eq!(key.as_str(), "0123abcd");
    assert!(key.opens("0123abcd") && key.opens(" 0123abcd\r\n"));
    for wrong in ["", "0123abc", "0123abcde", "0123abce", "1123abcd"] {
        assert!(!key.opens(wrong), "{wrong}");
    }
}

#[test]
fn an_empty_file_holds_no_key() {
    assert!(SpareKey::read("").is_none());
    assert!(SpareKey::read(" \n").is_none());
}

#[test]
fn the_key_is_read_from_a_bearer_header_alone() {
    assert_eq!(SpareKey::bearer("Bearer abc"), Some("abc"));
    assert_eq!(SpareKey::bearer("bearer abc"), Some("abc"));
    assert_eq!(SpareKey::bearer("Basic abc"), None);
    assert_eq!(SpareKey::bearer("abc"), None);
    assert_eq!(SpareKey::bearer(""), None);
}
