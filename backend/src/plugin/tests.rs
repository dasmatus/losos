//! Tests of `plugin`.

use super::*;

#[test]
fn routes_match_by_segment() {
    assert_eq!(match_route("/api/look", "/api/look"), Some(vec![]));
    assert_eq!(match_route("/api/look", "/api/look/"), None);
    assert_eq!(match_route("/api/look", "/api/looks"), None);
    assert_eq!(
        match_route("/api/look/widgets/{id}", "/api/look/widgets/w12"),
        Some(vec![("id".to_string(), "w12".to_string())])
    );
    assert_eq!(
        match_route("/api/look/widgets/{id}", "/api/look/widgets/a%20b"),
        Some(vec![("id".to_string(), "a b".to_string())])
    );
    assert_eq!(
        match_route("/api/look/widgets/{id}", "/api/look/widgets/"),
        None
    );
    assert_eq!(
        match_route("/api/look/widgets/{id}", "/api/look/widgets/a/b"),
        None
    );
    assert_eq!(match_route("/api/x/{id}", "/api/x/%ff"), None, "not UTF-8");
}
