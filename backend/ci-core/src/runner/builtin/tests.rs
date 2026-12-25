use super::{Builtin, Map};
use serde_json::json;

#[test]
fn github_s_services_are_answered_here() {
    assert_eq!(Builtin::of("Actions/Checkout@v4"), Some(Builtin::Checkout));
    assert_eq!(Builtin::of("actions/cache/save@v4"), Some(Builtin::Cache));
    assert_eq!(Builtin::of("actions/setup-node@v4"), None);
    assert!(!Builtin::checkout(&Map::new()).starts_with("##"));
    let with = [("repository".into(), json!("a/b"))].into_iter().collect();
    assert!(Builtin::checkout(&with).starts_with("##[warning]"));
}
