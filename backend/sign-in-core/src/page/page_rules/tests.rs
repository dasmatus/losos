use super::PageRules;
use crate::redirect::Target;

#[test]
fn splits_the_original_address() {
    let split = |url: &str| PageRules::split_url(url);
    assert_eq!(
        split("https://box.local/cloud/?a=1"),
        Some(("box.local".into(), "/cloud/?a=1".into()))
    );
    assert_eq!(
        split("https://box.local"),
        Some(("box.local".into(), "/".into()))
    );
    assert_eq!(
        split("https://box.local?x"),
        Some(("box.local".into(), "/?x".into()))
    );
    assert_eq!(split("https:///x"), None);
    assert_eq!(split("box.local/x"), None);
}

#[test]
fn only_the_same_name_is_from_here() {
    assert!(PageRules::is_from("https://BOX.local", "box.local"));
    assert!(!PageRules::is_from("https://evil.example", "box.local"));
    assert!(!PageRules::is_from("null", "box.local"));
}

#[test]
fn the_second_step_keeps_where_the_person_was_going() {
    let target = Target::check("/cloud/?a=1&b", "box.local");
    assert_eq!(
        PageRules::second_address(target.as_ref()),
        "/auth/?rd=%2Fcloud%2F%3Fa%3D1%26b"
    );
    assert_eq!(PageRules::second_address(None), "/auth/");
    assert_eq!(PageRules::after(target.as_ref()), "/cloud/?a=1&b");
    assert_eq!(PageRules::after(None), "/");
}
