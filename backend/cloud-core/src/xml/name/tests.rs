use super::*;

#[test]
fn every_namespace_is_declared_and_found_by_its_address() {
    for space in Namespace::all() {
        assert_eq!(Namespace::of(space.uri()), Some(space));
        let declared = std::format!(r#"xmlns:{}="{}""#, space.prefix(), space.uri());
        assert!(Namespace::declarations().contains(&declared));
    }
    assert_eq!(Namespace::of("urn:x"), None);
}
