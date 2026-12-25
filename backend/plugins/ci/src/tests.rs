use super::*;

#[test]
fn paths_map_onto_the_page_socket() {
    assert_eq!(target("/api/ci", ""), Some("/ci".into()));
    assert_eq!(
        target("/api/ci/runs", "owner=a&repo=b"),
        Some("/ci/runs?owner=a&repo=b".into())
    );
    assert_eq!(target("/api/cix", ""), None);
    assert_eq!(target("/api/pins", ""), None);
}
