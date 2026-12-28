use super::Upstream;

#[test]
fn an_empty_address_is_none() {
    assert!(!Upstream::is_set(None));
    assert!(!Upstream::is_set(Some(" ")));
    assert!(Upstream::is_set(Some("/srv/losos.git")));
    assert_eq!(Upstream::or_default(Some(" ".into())), Upstream::address());
    assert_eq!(Upstream::or_default(Some("/a".into())), "/a");
}

#[test]
fn a_clone_without_a_head_is_on_main() {
    assert_eq!(Upstream::default_branch(Some("trunk\n")), "trunk");
    assert_eq!(Upstream::default_branch(Some("\n")), "main");
    assert_eq!(Upstream::default_branch(None), "main");
}
